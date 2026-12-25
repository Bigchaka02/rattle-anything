use std::ffi::OsString;
use std::sync::{Arc, Mutex, OnceLock};

use super::tzdata;

pub(super) struct ZoneData {
    pub trans: &'static [i64],
    pub types: &'static [u8],
    pub offsets: &'static [i32],
    pub fin: Option<Final>,
}

#[derive(Clone, Copy)]
pub(super) struct Final {
    pub rule: u8,
    pub raw: i32,
    pub year: i32,
}

pub struct Zone {
    kind: Kind,
}

enum Kind {
    Olson {
        data: &'static ZoneData,
        fin: Option<(Simple, f64)>,
    },
    Simple(Simple),
}

impl Zone {
    pub fn utc() -> Self {
        Zone {
            kind: Kind::Simple(Simple::fixed(0)),
        }
    }

    pub fn named(id: &[u8]) -> Option<Self> {
        let at = tzdata::NAMES
            .binary_search_by(|(name, _)| name.as_bytes().cmp(id))
            .ok()?;
        let data = &tzdata::ZONES[usize::from(tzdata::NAMES[at].1)];
        let fin = data.fin.map(|f| {
            let r = tzdata::RULES[usize::from(f.rule)];
            let start = Rule::decode(r[0], r[1], r[2], r[3] * 1000, r[4]);
            let end = Rule::decode(r[5], r[6], r[7], r[8] * 1000, r[9]);
            let zone = Simple {
                raw: f.raw * 1000,
                rules: Some((start, end)),
                savings: r[10] * 1000,
            };
            (
                zone,
                days_from_civil(i64::from(f.year), 0, 1) as f64 * MS_PER_DAY,
            )
        });
        Some(Zone {
            kind: Kind::Olson { data, fin },
        })
    }

    fn fixed(raw_ms: i32) -> Self {
        Zone {
            kind: Kind::Simple(Simple::fixed(raw_ms)),
        }
    }

    pub fn offset(&self, t: f64) -> f64 {
        let (raw, dst) = self.offsets(t);
        f64::from(raw + dst)
    }

    pub fn offset_from_local(&self, local: f64) -> f64 {
        let (raw, dst) = match &self.kind {
            Kind::Olson {
                fin: Some((zone, start)),
                ..
            } if local >= *start => zone.offsets_from_local(local),
            Kind::Olson { data, .. } => historical(data, local, true),
            Kind::Simple(zone) => zone.offsets_from_local(local),
        };
        f64::from(raw + dst)
    }

    fn offsets(&self, t: f64) -> (i32, i32) {
        match &self.kind {
            Kind::Olson {
                fin: Some((zone, start)),
                ..
            } if t >= *start => zone.offsets(t),
            Kind::Olson { data, .. } => historical(data, t, false),
            Kind::Simple(zone) => zone.offsets(t),
        }
    }

    fn raw_offset_now(&self) -> i32 {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_millis() as f64);
        self.offsets(now).0
    }
}

const MS_PER_DAY: f64 = 86_400_000.0;

fn historical(zone: &ZoneData, date: f64, local: bool) -> (i32, i32) {
    let at = |idx: isize| -> (i32, i32) {
        let ty = if idx >= 0 {
            usize::from(zone.types[idx as usize])
        } else {
            0
        };
        (zone.offsets[2 * ty], zone.offsets[2 * ty + 1])
    };
    let scaled = |(raw, dst): (i32, i32)| (raw * 1000, dst * 1000);
    if zone.trans.is_empty() {
        return scaled(at(-1));
    }
    let sec = (date / 1000.0).floor();
    let limit = if local { sec + 86_400.0 } else { sec };
    let mut idx = zone.trans.partition_point(|&t| t as f64 <= limit) as isize - 1;
    while idx >= 0 {
        let mut transition = zone.trans[idx as usize];
        if local {
            let (raw_before, dst_before) = at(idx - 1);
            let (raw_after, dst_after) = at(idx);
            let (before, after) = (raw_before + dst_before, raw_after + dst_after);
            transition += i64::from(if after - before >= 0 { after } else { before });
        }
        if sec >= transition as f64 {
            break;
        }
        idx -= 1;
    }
    scaled(at(idx))
}

#[derive(Clone, Copy)]
struct Simple {
    raw: i32,
    rules: Option<(Rule, Rule)>,
    savings: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Dom,
    DowInMonth,
    DowGeDom,
    DowLeDom,
}

const WALL_TIME: i32 = 0;
const UTC_TIME: i32 = 2;

#[derive(Clone, Copy)]
struct Rule {
    month: i32,
    day: i32,
    day_of_week: i32,
    time: i32,
    time_mode: i32,
    mode: Mode,
}

impl Rule {
    fn decode(month: i32, day: i32, day_of_week: i32, time: i32, time_mode: i32) -> Rule {
        let (day, day_of_week, mode) = if day_of_week == 0 {
            (day, day_of_week, Mode::Dom)
        } else if day_of_week > 0 {
            (day, day_of_week, Mode::DowInMonth)
        } else if day > 0 {
            (day, -day_of_week, Mode::DowGeDom)
        } else {
            (-day, -day_of_week, Mode::DowLeDom)
        };
        Rule {
            month,
            day,
            day_of_week,
            time,
            time_mode,
            mode,
        }
    }
}

impl Simple {
    fn fixed(raw: i32) -> Simple {
        Simple {
            raw,
            rules: None,
            savings: 3_600_000,
        }
    }

    fn offsets(&self, date: f64) -> (i32, i32) {
        match fields(date + f64::from(self.raw)) {
            Some(f) => (self.raw, self.offset_at(f) - self.raw),
            None => (0, 0),
        }
    }

    fn offsets_from_local(&self, date: f64) -> (i32, i32) {
        if fields(date).is_none() {
            return (0, 0);
        }
        match fields(date - f64::from(self.savings)) {
            Some(f) => (self.raw, self.offset_at(f) - self.raw),
            None => (0, 0),
        }
    }

    fn offset_at(&self, f: Fields) -> i32 {
        let Some((start, end)) = &self.rules else {
            return self.raw;
        };
        if f.year < 0 {
            return self.raw;
        }
        let southern = start.month > end.month;
        let start_delta = if start.time_mode == UTC_TIME {
            -self.raw
        } else {
            0
        };
        let start_compare = compare_to_rule(f, start_delta, start);
        let mut end_compare = 0;
        if southern != (start_compare >= 0) {
            let end_delta = match end.time_mode {
                WALL_TIME => self.savings,
                UTC_TIME => -self.raw,
                _ => 0,
            };
            end_compare = compare_to_rule(f, end_delta, end);
        }
        if (!southern && start_compare >= 0 && end_compare < 0)
            || (southern && (start_compare >= 0 || end_compare < 0))
        {
            self.raw + self.savings
        } else {
            self.raw
        }
    }
}

fn compare_to_rule(f: Fields, millis_delta: i32, rule: &Rule) -> i32 {
    let month_len = month_length(f.year, f.month);
    let prev_month_len = if f.month > 0 {
        month_length(f.year, f.month - 1)
    } else {
        31
    };
    let (mut month, mut day_of_month, mut day_of_week) = (f.month, f.day, f.day_of_week);
    let mut millis = f.millis + millis_delta;
    while millis >= 86_400_000 {
        millis -= 86_400_000;
        day_of_month += 1;
        day_of_week = 1 + (day_of_week % 7);
        if day_of_month > month_len {
            day_of_month = 1;
            month += 1;
        }
    }
    while millis < 0 {
        millis += 86_400_000;
        day_of_month -= 1;
        day_of_week = 1 + ((day_of_week + 5) % 7);
        if day_of_month < 1 {
            day_of_month = prev_month_len;
            month -= 1;
        }
    }
    if month != rule.month {
        return if month < rule.month { -1 } else { 1 };
    }
    let rule_day = rule.day.min(month_len);
    let rule_day_of_week = rule.day_of_week;
    let rule_day_of_month = match rule.mode {
        Mode::Dom => rule_day,
        Mode::DowInMonth if rule_day > 0 => {
            1 + (rule_day - 1) * 7 + (7 + rule_day_of_week - (day_of_week - day_of_month + 1)) % 7
        }
        Mode::DowInMonth => {
            month_len + (rule_day + 1) * 7
                - (7 + (day_of_week + month_len - day_of_month) - rule_day_of_week) % 7
        }
        Mode::DowGeDom => {
            rule_day + (49 + rule_day_of_week - rule_day - day_of_week + day_of_month) % 7
        }
        Mode::DowLeDom => {
            rule_day - (49 - rule_day_of_week + rule_day + day_of_week - day_of_month) % 7
        }
    };
    if day_of_month != rule_day_of_month {
        return if day_of_month < rule_day_of_month {
            -1
        } else {
            1
        };
    }
    match millis.cmp(&rule.time) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

#[derive(Clone, Copy)]
struct Fields {
    year: i32,
    month: i32,
    day: i32,
    day_of_week: i32,
    millis: i32,
}

const DAYS_BEFORE: [i32; 24] = [
    0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 0, 31, 60, 91, 121, 152, 182, 213, 244,
    274, 305, 335,
];
const MONTH_LENGTH: [i32; 24] = [
    31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31, 31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
];

fn is_leap(year: i32) -> bool {
    (year & 3) == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn month_length(year: i32, month: i32) -> i32 {
    MONTH_LENGTH[(month + if is_leap(year) { 12 } else { 0 }) as usize]
}

fn fields(time: f64) -> Option<Fields> {
    let day = (time / MS_PER_DAY).floor();
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&day) {
        return None;
    }
    let millis = (time.floor() - day * MS_PER_DAY) as i32;
    let day = i64::from(day as i32) + 719_162;
    if i32::try_from(day).is_err() {
        return None;
    }
    let n400 = day.div_euclid(146_097);
    let rest = day.rem_euclid(146_097);
    let n100 = rest.div_euclid(36_524);
    let rest = rest.rem_euclid(36_524);
    let n4 = rest.div_euclid(1461);
    let rest = rest.rem_euclid(1461);
    let n1 = rest.div_euclid(365);
    let rest = rest.rem_euclid(365);
    let mut year = 400 * n400 + 100 * n100 + 4 * n4 + n1;
    let doy = if n100 == 4 || n1 == 4 {
        365
    } else {
        year += 1;
        rest
    } + 1;
    let year = year as i32;
    let doy = doy as i32;
    let mut day_of_week = ((day + 1) % 7) as i32;
    day_of_week += if day_of_week < 0 { 8 } else { 1 };
    let leap = is_leap(year);
    let march1 = if leap { 60 } else { 59 };
    let correction = if doy > march1 {
        if leap { 1 } else { 2 }
    } else {
        0
    };
    let month = (12 * (doy - 1 + correction) + 6) / 367;
    let day = doy - DAYS_BEFORE[(month + if leap { 12 } else { 0 }) as usize];
    Some(Fields {
        year,
        month,
        day,
        day_of_week,
        millis,
    })
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let (y, from_march) = if month < 2 {
        (year - 1, month + 10)
    } else {
        (year, month - 2)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * from_march + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn current() -> Arc<Zone> {
    static CURRENT: Mutex<Option<(Option<OsString>, Arc<Zone>)>> = Mutex::new(None);
    thread_local! {
        static SEEN: std::cell::RefCell<Option<(Option<OsString>, Arc<Zone>)>> =
            const { std::cell::RefCell::new(None) };
    }
    let tz = std::env::var_os("TZ");
    if let Some(zone) = SEEN.with_borrow(|seen| {
        seen.as_ref()
            .filter(|(seen_tz, _)| *seen_tz == tz)
            .map(|(_, zone)| zone.clone())
    }) {
        return zone;
    }
    let zone = {
        let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
        match &*current {
            Some((seen_tz, zone)) if *seen_tz == tz => zone.clone(),
            _ => {
                let zone = Arc::new(detect());
                *current = Some((tz.clone(), zone.clone()));
                zone
            }
        }
    };
    SEEN.with_borrow_mut(|seen| *seen = Some((tz, zone.clone())));
    zone
}

pub fn at_load() -> Arc<Zone> {
    static AT_LOAD: OnceLock<Arc<Zone>> = OnceLock::new();
    AT_LOAD.get_or_init(current).clone()
}

fn detect() -> Zone {
    let (id, raw_offset) = host::id_and_raw_offset();
    if id.is_empty() {
        return Zone::named(b"Etc/Unknown").unwrap_or_else(Zone::utc);
    }
    let zone = Zone::named(&id)
        .filter(|zone| !((3..=4).contains(&id.len()) && zone.raw_offset_now() != raw_offset));
    zone.unwrap_or_else(|| Zone::fixed(raw_offset))
}

#[cfg(any(unix, test))]
fn is_valid_olson_id(id: &[u8]) -> bool {
    let mut i = 0;
    while i < id.len() && !id[i].is_ascii_digit() && id[i] != b',' {
        i += 1;
    }
    let max = i + 2;
    while i < id.len() && id[i].is_ascii_digit() && i < max {
        i += 1;
    }
    i == id.len() || matches!(id, b"PST8PDT" | b"MST7MDT" | b"CST6CDT" | b"EST5EDT")
}

#[cfg(any(unix, test))]
fn skip_zone_id_prefix(id: &[u8]) -> &[u8] {
    id.strip_prefix(b"posix/")
        .or_else(|| id.strip_prefix(b"right/"))
        .unwrap_or(id)
}

#[cfg(unix)]
#[allow(unsafe_code)]
mod host {
    use std::ffi::{CStr, c_char, c_int, c_long};
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    use std::path::Path;

    use super::{is_valid_olson_id, skip_zone_id_prefix};

    #[repr(C)]
    struct Tm {
        sec: c_int,
        min: c_int,
        hour: c_int,
        mday: c_int,
        mon: c_int,
        year: c_int,
        wday: c_int,
        yday: c_int,
        isdst: c_int,
        gmtoff: c_long,
        zone: *const c_char,
    }

    impl Tm {
        fn zeroed() -> Tm {
            Tm {
                sec: 0,
                min: 0,
                hour: 0,
                mday: 0,
                mon: 0,
                year: 0,
                wday: 0,
                yday: 0,
                isdst: 0,
                gmtoff: 0,
                zone: std::ptr::null(),
            }
        }
    }

    // SAFETY: POSIX's declarations of these functions and variables (`time_t` is a `long` on
    // the platforms Node runs on).
    unsafe extern "C" {
        fn tzset();
        static tzname: [*const c_char; 2];
        fn localtime_r(t: *const c_long, tm: *mut Tm) -> *mut Tm;
        #[cfg(any(target_env = "gnu", target_os = "macos", target_os = "android"))]
        static timezone: c_long;
        #[cfg(not(any(target_env = "gnu", target_os = "macos", target_os = "android")))]
        fn localtime(t: *const c_long) -> *mut Tm;
        #[cfg(not(any(target_env = "gnu", target_os = "macos", target_os = "android")))]
        fn gmtime(t: *const c_long) -> *mut Tm;
        #[cfg(not(any(target_env = "gnu", target_os = "macos", target_os = "android")))]
        fn mktime(tm: *mut Tm) -> c_long;
    }

    const TZDEFAULT: &str = "/etc/localtime";
    const TZZONEINFO: &str = "/usr/share/zoneinfo/";
    const TZZONEINFOTAIL: &[u8] = b"/zoneinfo/";

    pub(super) fn id_and_raw_offset() -> (Vec<u8>, i32) {
        // SAFETY: `tzset` reads `TZ` and sets the C library's zone variables, as ICU has it do.
        unsafe { tzset() };
        let id = tzname0();
        (id, uprv_timezone().saturating_mul(-1000))
    }

    fn tzname0() -> Vec<u8> {
        if let Some(tz) = std::env::var_os("TZ") {
            let tz = tz.as_bytes();
            if is_valid_olson_id(tz) {
                let tz = tz.strip_prefix(b":").unwrap_or(tz);
                return skip_zone_id_prefix(tz).to_vec();
            }
        }
        match std::fs::canonicalize(TZDEFAULT) {
            Ok(real) if real.as_os_str().as_bytes() != TZDEFAULT.as_bytes() => {
                let mut buffer = real.into_os_string().into_vec();
                let mut tail = find(&buffer, TZZONEINFOTAIL);
                if tail.is_none_or(|at| &buffer[at + TZZONEINFOTAIL.len()..] == b"posixrules")
                    && let Ok(link) = std::fs::read_link(TZDEFAULT)
                    && !link.as_os_str().is_empty()
                {
                    buffer = link.into_os_string().into_vec();
                    tail = find(&buffer, TZZONEINFOTAIL);
                }
                if let Some(at) = tail {
                    let id = skip_zone_id_prefix(&buffer[at + TZZONEINFOTAIL.len()..]);
                    if is_valid_olson_id(id) {
                        return id.to_vec();
                    }
                }
            }
            _ => {
                if let Some(id) = search_for_tz_file()
                    && is_valid_olson_id(&id)
                {
                    return id;
                }
            }
        }
        from_tzname()
    }

    fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
        haystack.windows(needle.len()).position(|w| w == needle)
    }

    fn search_for_tz_file() -> Option<Vec<u8>> {
        let wanted = std::fs::read(TZDEFAULT).ok()?;
        search(Path::new(TZZONEINFO), &wanted).map(|found| {
            let found = found.into_os_string().into_vec();
            let skip = TZZONEINFO.len().min(found.len());
            skip_zone_id_prefix(&found[skip..]).to_vec()
        })
    }

    fn search(dir: &Path, wanted: &[u8]) -> Option<std::path::PathBuf> {
        for entry in std::fs::read_dir(dir).ok()? {
            let Ok(entry) = entry else {
                return None;
            };
            let name = entry.file_name();
            if name == "posixrules" || name == "localtime" {
                continue;
            }
            let path = dir.join(&name);
            if std::fs::read_dir(&path).is_ok() {
                if let Some(found) = search(&path, wanted) {
                    return Some(found);
                }
            } else if std::fs::read(&path).is_ok_and(|bytes| bytes == wanted) {
                return Some(path);
            }
        }
        None
    }

    fn from_tzname() -> Vec<u8> {
        let mut june = Tm::zeroed();
        let mut december = Tm::zeroed();
        // SAFETY: both pointers are to live `Tm` values; the times are ICU's two solstices.
        let (june_dst, december_dst) = unsafe {
            localtime_r(&1_182_478_260, &mut june);
            localtime_r(&1_198_332_540, &mut december);
            (june.isdst, december.isdst)
        };
        let daylight = if december_dst > 0 {
            2
        } else if june_dst > 0 {
            1
        } else {
            0
        };
        // SAFETY: `tzname` holds two C strings once `tzset` has run.
        let name = |i: usize| unsafe {
            let p = tzname[i];
            if p.is_null() {
                Vec::new()
            } else {
                CStr::from_ptr(p).to_bytes().to_vec()
            }
        };
        let (std_name, dst_name) = (name(0), name(1));
        let offset = uprv_timezone();
        OFFSET_ZONE_MAPPINGS
            .iter()
            .find(|m| {
                m.0 == offset
                    && m.1 == daylight
                    && m.2.as_bytes() == std_name.as_slice()
                    && m.3.as_bytes() == dst_name.as_slice()
            })
            .map_or(std_name, |m| m.4.as_bytes().to_vec())
    }

    #[cfg(any(target_env = "gnu", target_os = "macos", target_os = "android"))]
    fn uprv_timezone() -> i32 {
        // SAFETY: a plain read of the C library's `timezone`, which `tzset` sets.
        unsafe { timezone as i32 }
    }

    #[cfg(not(any(target_env = "gnu", target_os = "macos", target_os = "android")))]
    fn uprv_timezone() -> i32 {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as c_long);
        // SAFETY: `localtime` and `gmtime` return static buffers that are copied at once.
        unsafe {
            let local = localtime(&now);
            if local.is_null() {
                return 0;
            }
            let mut tm = std::ptr::read(local);
            let dst_checked = tm.isdst != 0;
            let t1 = mktime(&mut tm);
            let utc = gmtime(&now);
            if utc.is_null() {
                return 0;
            }
            let mut tm = std::ptr::read(utc);
            let t2 = mktime(&mut tm);
            let mut tdiff = (t2 - t1) as i32;
            if dst_checked {
                tdiff += 3600;
            }
            tdiff
        }
    }

    const OFFSET_ZONE_MAPPINGS: [(i32, i32, &str, &str, &str); 59] = [
        (-45900, 2, "CHAST", "CHADT", "Pacific/Chatham"),
        (-43200, 1, "PETT", "PETST", "Asia/Kamchatka"),
        (-43200, 2, "NZST", "NZDT", "Pacific/Auckland"),
        (-43200, 1, "ANAT", "ANAST", "Asia/Anadyr"),
        (-39600, 1, "MAGT", "MAGST", "Asia/Magadan"),
        (-37800, 2, "LHST", "LHST", "Australia/Lord_Howe"),
        (-36000, 2, "EST", "EST", "Australia/Sydney"),
        (-36000, 1, "SAKT", "SAKST", "Asia/Sakhalin"),
        (-36000, 1, "VLAT", "VLAST", "Asia/Vladivostok"),
        (-34200, 2, "CST", "CST", "Australia/South"),
        (-32400, 1, "YAKT", "YAKST", "Asia/Yakutsk"),
        (-32400, 1, "CHOT", "CHOST", "Asia/Choibalsan"),
        (-31500, 2, "CWST", "CWST", "Australia/Eucla"),
        (-28800, 1, "IRKT", "IRKST", "Asia/Irkutsk"),
        (-28800, 1, "ULAT", "ULAST", "Asia/Ulaanbaatar"),
        (-28800, 2, "WST", "WST", "Australia/West"),
        (-25200, 1, "HOVT", "HOVST", "Asia/Hovd"),
        (-25200, 1, "KRAT", "KRAST", "Asia/Krasnoyarsk"),
        (-21600, 1, "NOVT", "NOVST", "Asia/Novosibirsk"),
        (-21600, 1, "OMST", "OMSST", "Asia/Omsk"),
        (-18000, 1, "YEKT", "YEKST", "Asia/Yekaterinburg"),
        (-14400, 1, "SAMT", "SAMST", "Europe/Samara"),
        (-14400, 1, "AMT", "AMST", "Asia/Yerevan"),
        (-14400, 1, "AZT", "AZST", "Asia/Baku"),
        (-10800, 1, "AST", "ADT", "Asia/Baghdad"),
        (-10800, 1, "MSK", "MSD", "Europe/Moscow"),
        (-10800, 1, "VOLT", "VOLST", "Europe/Volgograd"),
        (-7200, 0, "EET", "CEST", "Africa/Tripoli"),
        (-7200, 1, "EET", "EEST", "Europe/Athens"),
        (-7200, 1, "IST", "IDT", "Asia/Jerusalem"),
        (-3600, 0, "CET", "WEST", "Africa/Algiers"),
        (-3600, 2, "WAT", "WAST", "Africa/Windhoek"),
        (0, 1, "GMT", "IST", "Europe/Dublin"),
        (0, 1, "GMT", "BST", "Europe/London"),
        (0, 0, "WET", "WEST", "Africa/Casablanca"),
        (0, 0, "WET", "WET", "Africa/El_Aaiun"),
        (3600, 1, "AZOT", "AZOST", "Atlantic/Azores"),
        (3600, 1, "EGT", "EGST", "America/Scoresbysund"),
        (10800, 1, "PMST", "PMDT", "America/Miquelon"),
        (10800, 2, "UYT", "UYST", "America/Montevideo"),
        (10800, 1, "WGT", "WGST", "America/Godthab"),
        (10800, 2, "BRT", "BRST", "Brazil/East"),
        (12600, 1, "NST", "NDT", "America/St_Johns"),
        (14400, 1, "AST", "ADT", "Canada/Atlantic"),
        (14400, 2, "AMT", "AMST", "America/Cuiaba"),
        (14400, 2, "CLT", "CLST", "Chile/Continental"),
        (14400, 2, "FKT", "FKST", "Atlantic/Stanley"),
        (14400, 2, "PYT", "PYST", "America/Asuncion"),
        (18000, 1, "CST", "CDT", "America/Havana"),
        (18000, 1, "EST", "EDT", "US/Eastern"),
        (21600, 2, "EAST", "EASST", "Chile/EasterIsland"),
        (21600, 0, "CST", "MDT", "Canada/Saskatchewan"),
        (21600, 0, "CST", "CDT", "America/Guatemala"),
        (21600, 1, "CST", "CDT", "US/Central"),
        (25200, 1, "MST", "MDT", "US/Mountain"),
        (28800, 0, "PST", "PST", "Pacific/Pitcairn"),
        (28800, 1, "PST", "PDT", "US/Pacific"),
        (32400, 1, "AKST", "AKDT", "US/Alaska"),
        (36000, 1, "HAST", "HADT", "US/Aleutian"),
    ];
}

#[cfg(not(unix))]
mod host {
    pub(super) fn id_and_raw_offset() -> (Vec<u8>, i32) {
        let id = std::env::var("TZ").unwrap_or_default().into_bytes();
        match super::Zone::named(&id) {
            Some(zone) => (id, zone.raw_offset_now()),
            None => (b"Etc/UTC".to_vec(), 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(zone: &str, iso_utc: f64) -> f64 {
        Zone::named(zone.as_bytes()).unwrap().offset(iso_utc) / 3_600_000.0
    }

    #[test]
    fn reads_transitions_and_final_rules() {
        assert_eq!(at("America/New_York", 1_705_320_000_000.0), -5.0);
        assert_eq!(at("America/New_York", 1_721_044_800_000.0), -4.0);
        assert_eq!(at("Europe/Berlin", 1_721_044_800_000.0), 2.0);
        assert_eq!(at("Australia/Sydney", 1_705_320_000_000.0), 11.0);
        assert_eq!(at("America/New_York", 648_043_200_000.0), -4.0);
        assert_eq!(at("Etc/Unknown", 0.0), 0.0);
        assert!(Zone::named(b"Mars/Olympus").is_none());
    }

    #[test]
    fn reads_local_times_in_gaps_and_repeats_as_v8() {
        let ny = Zone::named(b"America/New_York").unwrap();
        let gap = days_from_civil(2024, 2, 10) as f64 * MS_PER_DAY + 2.5 * 3_600_000.0;
        assert_eq!(ny.offset_from_local(gap), -5.0 * 3_600_000.0);
        let repeat = days_from_civil(2024, 10, 3) as f64 * MS_PER_DAY + 1.5 * 3_600_000.0;
        assert_eq!(ny.offset_from_local(repeat), -4.0 * 3_600_000.0);
        let repeat = days_from_civil(1990, 9, 28) as f64 * MS_PER_DAY + 1.5 * 3_600_000.0;
        assert_eq!(ny.offset_from_local(repeat), -4.0 * 3_600_000.0);
        let gap = days_from_civil(1990, 3, 1) as f64 * MS_PER_DAY + 2.5 * 3_600_000.0;
        assert_eq!(ny.offset_from_local(gap), -5.0 * 3_600_000.0);
    }

    #[test]
    fn reads_ids_as_icu() {
        assert!(is_valid_olson_id(b"Europe/Berlin"));
        assert!(is_valid_olson_id(b"Etc/GMT+11"));
        assert!(is_valid_olson_id(b""));
        assert!(is_valid_olson_id(b"EST5EDT"));
        assert!(!is_valid_olson_id(b"EST5EDT,M3.2.0,M11.1.0"));
        assert!(!is_valid_olson_id(b"CST-7CDT"));
        assert!(is_valid_olson_id(b"JST-9"));
        assert_eq!(skip_zone_id_prefix(b"posix/Asia/Tokyo"), b"Asia/Tokyo");
        assert_eq!(skip_zone_id_prefix(b"right/UTC"), b"UTC");
    }

    #[test]
    fn computes_fields_as_icu() {
        let f = fields(0.0).unwrap();
        assert_eq!(
            (f.year, f.month, f.day, f.day_of_week, f.millis),
            (1970, 0, 1, 5, 0)
        );
        let f = fields(-1.0).unwrap();
        assert_eq!(
            (f.year, f.month, f.day, f.day_of_week, f.millis),
            (1969, 11, 31, 4, 86_399_999)
        );
        let f = fields(days_from_civil(0, 1, 29) as f64 * MS_PER_DAY).unwrap();
        assert_eq!((f.year, f.month, f.day, f.day_of_week), (0, 1, 29, 3));
    }
}
