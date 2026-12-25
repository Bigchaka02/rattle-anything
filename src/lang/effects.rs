use super::Lang;
use std::collections::HashMap;

pub const RETURNS_NOTHING: &str = "returns nothing: the recording only compares return values, \
     so a port that does nothing would pass";

pub fn returns_nothing(returns: &str) -> bool {
    let r = returns.trim();
    let inner = r
        .strip_prefix("Promise<")
        .and_then(|r| r.strip_suffix('>'))
        .unwrap_or(r)
        .trim();
    matches!(inner, "void" | "undefined" | "null" | "never")
}

const MUTATORS: &[&str] = &[
    "push",
    "pop",
    "shift",
    "unshift",
    "splice",
    "sort",
    "reverse",
    "fill",
    "copywithin",
    "set",
    "add",
    "delete",
    "clear",
    "append",
    "extend",
    "insert",
    "remove",
    "discard",
    "update",
    "setdefault",
    "popitem",
    "popleft",
    "appendleft",
    "extendleft",
    "put",
    "putall",
    "putifabsent",
    "addall",
    "removeall",
    "retainall",
    "removeif",
    "offer",
    "poll",
    "addfirst",
    "addlast",
    "removefirst",
    "removelast",
    "addrange",
    "removeat",
    "removerange",
    "removeall",
    "setlength",
    "sortby",
    "sortwith",
    "shuffle",
    "swap",
    "prepend",
    "delete_at",
    "delete_if",
    "keep_if",
    "store",
    "write",
];

fn library_mutators(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Java => JVM_MUTATORS,
        Lang::Kotlin => &[
            "getOrPut",
            "minusAssign",
            "plusAssign",
            "removeFirstOrNull",
            "removeLastOrNull",
            "sortByDescending",
            "sortDescending",
        ],
        Lang::Csharp => &[
            "ExceptWith",
            "InsertRange",
            "IntersectWith",
            "RemoveWhere",
            "SymmetricExceptWith",
            "TryAdd",
            "UnionWith",
        ],
        _ => &[],
    }
}

const JVM_MUTATORS: &[&str] = &[
    "compute",
    "computeIfAbsent",
    "computeIfPresent",
    "merge",
    "offerFirst",
    "offerLast",
    "pollFirst",
    "pollFirstEntry",
    "pollLast",
    "pollLastEntry",
    "removeFirstOccurrence",
    "removeLastOccurrence",
    "replace",
    "replaceAll",
];

fn prints(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Ts => &[
            "console.log(",
            "console.error(",
            "console.warn(",
            "console.info(",
            "console.debug(",
            "console.table(",
            "console.dir(",
            "console.dirxml(",
            "console.count(",
            "console.group(",
            "console.groupCollapsed(",
            "console.timeEnd(",
            "console.timeLog(",
            "console.trace(",
            "console.assert(",
            "process.stdout.write(",
            "process.stderr.write(",
        ],
        Lang::Python => &["print(", "sys.stdout.write(", "sys.stderr.write("],
        Lang::C => &[
            "printf(",
            "puts(",
            "putchar(",
            "putc(",
            "fputc(",
            "fputs(",
            "fprintf(",
            "dprintf(",
            "vprintf(",
            "vfprintf(",
            "fwrite(",
            "perror(",
            "wprintf(",
            "fwprintf(",
            "vwprintf(",
            "vfwprintf(",
            "putwchar(",
            "putwc(",
            "fputwc(",
            "fputws(",
        ],
        Lang::Go => &[
            "fmt.Print",
            "fmt.Fprint",
            "os.Stdout",
            "os.Stderr",
            "println(",
            "print(",
            "log.Print",
            "log.Fatal",
            "log.Panic",
            "slog.Info(",
            "slog.InfoContext(",
            "slog.Warn(",
            "slog.WarnContext(",
            "slog.Error(",
            "slog.ErrorContext(",
            "slog.Debug(",
            "slog.DebugContext(",
            "slog.Log(",
            "slog.LogAttrs(",
        ],
        Lang::Java => &["System.out.", "System.err.", ".printStackTrace()"],
        Lang::Kotlin => &[
            "println(",
            "print(",
            "System.out.",
            "System.err.",
            ".printStackTrace()",
        ],
        Lang::Ruby => &[
            "puts ", "puts(", "print ", "print(", "printf ", "printf(", "putc ", "putc(", "p",
            "$stdout", "$stderr", "STDOUT", "STDERR", "warn ", "warn(", "pp ", "pp(",
        ],
        Lang::Php => &[
            "echo ",
            "print ",
            "print(",
            "printf(",
            "vprintf(",
            "var_dump(",
            "print_r(",
            "error_log(",
        ],
        Lang::Csharp => &[
            "Console.Write",
            "Console.Out.",
            "Console.Error",
            "Console.OpenStandardOutput(",
            "Debug.Write",
            "Trace.Write",
        ],
        Lang::Powershell => &[
            "write-host",
            "write-error",
            "write-warning",
            "write-verbose",
            "write-information",
            "write-debug",
            "out-host",
            "out-file",
            "[console]::",
            "[system.console]::",
        ],
        Lang::Swift => &[
            "print(",
            "debugPrint(",
            "dump(",
            "NSLog(",
            "fputs(",
            "FileHandle.standardOutput",
            "FileHandle.standardError",
        ],
    }
}

fn environment(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Ts => &[
            "process.env",
            "process.cwd(",
            "path.resolve(",
            "path.posix.resolve(",
            "path.win32.resolve(",
            "os.homedir(",
            "os.hostname(",
            "os.tmpdir(",
            "os.userInfo(",
            "process.pid",
            "process.ppid",
            "process.argv",
            "process.argv0",
            "process.execArgv",
            "process.execPath",
            "process.getuid(",
            "process.geteuid(",
            "process.getgid(",
            "process.getegid(",
            "process.getgroups(",
            "os.cpus(",
            "os.availableParallelism(",
            "os.freemem(",
            "os.totalmem(",
            "os.loadavg(",
            "os.uptime(",
            "os.platform(",
            "os.type(",
            "os.release(",
            "os.version(",
            "os.arch(",
            "os.machine(",
            "os.networkInterfaces(",
            "process.platform",
            "process.arch",
            "process.version",
            "process.versions",
            "process.memoryUsage",
            "process.cpuUsage",
            "process.resourceUsage",
        ],
        Lang::Python => &[
            "os.environ",
            "os.getenv(",
            "environ[",
            "environ.get(",
            "getenv(",
            "sys.argv",
            "sys.orig_argv",
            "sys.executable",
            "os.getcwd(",
            "os.getcwdb(",
            "Path.home(",
            "Path.cwd(",
            "expanduser(",
            "os.path.expanduser(",
            "os.path.expandvars(",
            "os.path.abspath(",
            "os.path.realpath(",
            "os.getpid(",
            "os.getppid(",
            "getpass.getuser(",
            "tempfile.gettempdir(",
            "socket.gethostname(",
            "os.getlogin(",
            "os.getuid(",
            "os.geteuid(",
            "os.getgid(",
            "os.getegid(",
            "os.getgroups(",
            "os.cpu_count(",
            "multiprocessing.cpu_count(",
            "platform.node(",
            "os.uname(",
            "platform.uname(",
            "locale.getlocale(",
            "locale.getpreferredencoding(",
            "locale.getencoding(",
            "locale.getdefaultlocale(",
            "locale.localeconv(",
            "locale.nl_langinfo(",
            "time.tzname",
            "time.timezone",
            "time.altzone",
            "time.daylight",
            "shutil.get_terminal_size(",
            "os.get_terminal_size(",
            "shutil.disk_usage(",
            "os.getloadavg(",
            "os.times(",
            "shutil.which(",
            "platform.system(",
            "platform.machine(",
            "platform.processor(",
            "platform.release(",
            "platform.version(",
            "platform.platform(",
            "platform.architecture(",
            "platform.python_version(",
            "platform.python_version_tuple(",
            "platform.python_implementation(",
            "platform.libc_ver(",
            "platform.mac_ver(",
            "platform.win32_ver(",
            "platform.freedesktop_os_release(",
        ],
        Lang::Go => &[
            "os.Getenv(",
            "os.LookupEnv(",
            "os.Environ(",
            "os.Getwd(",
            "filepath.Abs(",
            "os.UserHomeDir(",
            "os.Hostname(",
            "os.ExpandEnv(",
            "os.TempDir(",
            "os.UserConfigDir(",
            "os.UserCacheDir(",
            "os.Args",
            "os.Executable(",
            "os.Getpid(",
            "os.Getppid(",
            "os.Getuid(",
            "os.Geteuid(",
            "os.Getgid(",
            "os.Getegid(",
            "os.Getgroups(",
            "user.Current(",
            "user.LookupId(",
            "runtime.NumCPU(",
            "runtime.GOMAXPROCS(",
            "runtime.NumGoroutine(",
            "runtime.ReadMemStats(",
        ],
        Lang::Java | Lang::Kotlin => &[
            "System.getenv(",
            "System.getProperty(",
            "System.lineSeparator(",
            "System.getProperties(",
            "InetAddress.getLocalHost(",
            "Locale.getDefault(",
            "TimeZone.getDefault(",
            "ZoneId.systemDefault(",
            "Charset.defaultCharset(",
            "Runtime.getRuntime(",
            "ProcessHandle.current(",
            ".absolutePath",
            ".canonicalPath",
            ".absoluteFile",
            ".canonicalFile",
            ".absolutePathString(",
            ".absolute(",
            ".toAbsolutePath(",
            ".toRealPath(",
            ".getAbsolutePath(",
            ".getCanonicalPath(",
            ".getAbsoluteFile(",
            ".getCanonicalFile(",
            "createTempFile(",
            "createTempDir(",
            "createTempDirectory(",
            ".createTempFile(",
            ".createTempDir(",
            ".createTempDirectory(",
        ],
        Lang::Ruby => &[
            "ENV[",
            "ENV.",
            "Dir.pwd",
            "Dir.getwd",
            "Dir.home",
            "Etc.",
            "Dir.tmpdir",
            "Dir.mktmpdir",
            "Socket.gethostname",
            "Process.pid",
            "Process.ppid",
            "Process.uid",
            "Process.euid",
            "Process.gid",
            "Process.egid",
            "Process.groups",
            "Gem.user_home",
            "File.expand_path(",
            "File.absolute_path(",
            "File.realpath(",
            "Pathname.pwd",
            "Pathname.getwd",
            "$$",
            "ARGV",
            "$PROGRAM_NAME",
            "$0",
        ],
        Lang::Php => &[
            "getenv(",
            "$_ENV",
            "$_SERVER",
            "getcwd(",
            "gethostname(",
            "sys_get_temp_dir(",
            "memory_get_usage(",
            "memory_get_peak_usage(",
            "sys_getloadavg(",
            "getmypid(",
            "getmyuid(",
            "get_current_user(",
            "php_uname(",
            "realpath(",
            "posix_getpid(",
            "posix_getppid(",
            "posix_getuid(",
            "posix_geteuid(",
            "posix_getegid(",
            "posix_getgid(",
            "posix_getgroups(",
            "posix_getlogin(",
            "posix_uname(",
            "getmygid(",
            "date_default_timezone_get(",
        ],
        Lang::Csharp => &[
            "Environment.GetEnvironmentVariable",
            "Environment.CurrentDirectory",
            "Environment.MachineName",
            "Environment.UserName",
            "Environment.GetFolderPath",
            "Directory.GetCurrentDirectory(",
            "Path.GetTempPath(",
            "Environment.ProcessId",
            "Environment.ProcessorCount",
            "Environment.OSVersion",
            "Environment.UserDomainName",
            "Environment.GetCommandLineArgs",
            "AppContext.BaseDirectory",
            "AppDomain.CurrentDomain",
            "Environment.ExpandEnvironmentVariables",
            "Environment.CommandLine",
            "Environment.SystemDirectory",
            "Environment.Is64BitProcess",
            "Environment.GetLogicalDrives",
            "TimeZoneInfo.Local",
            "CultureInfo.CurrentCulture",
            "CultureInfo.CurrentUICulture",
            "Dns.GetHostName(",
            "Process.GetCurrentProcess(",
            "Path.GetFullPath(",
            "Environment.ProcessPath",
            "Environment.WorkingSet",
        ],
        Lang::Powershell => &[
            "$env:",
            "[environment]::",
            "get-location",
            "$pwd",
            "$home",
            "[system.environment]::",
            "$pid",
            "[system.io.path]::gettemppath(",
            "[io.path]::gettemppath(",
            "resolve-path",
            "convert-path",
            "[system.io.path]::getfullpath(",
            "[io.path]::getfullpath(",
            "$pshome",
            "$psscriptroot",
            "$pscommandpath",
            "get-culture",
            "get-uiculture",
            "get-timezone",
            "$psculture",
            "$psuiculture",
        ],
        Lang::Swift => &[
            "ProcessInfo",
            "CommandLine.arguments",
            "CommandLine.argc",
            "FileManager.default.currentDirectoryPath",
            "FileManager.default.homeDirectoryForCurrentUser",
            "FileManager.default.temporaryDirectory",
            "NSHomeDirectory(",
            "NSTemporaryDirectory(",
            "NSUserName(",
            "NSFullUserName(",
            "getenv(",
            "getpid(",
            "getppid(",
            "getuid(",
            "geteuid(",
            "gethostname(",
            "Darwin.getpid(",
            "Darwin.getppid(",
            "Darwin.getuid(",
            "Darwin.geteuid(",
            "Darwin.gethostname(",
            "Glibc.getpid(",
            "Glibc.getppid(",
            "Glibc.getuid(",
            "Glibc.geteuid(",
            "Glibc.gethostname(",
            "TimeZone.current",
            "TimeZone.autoupdatingCurrent",
            "Locale.current",
            "Locale.autoupdatingCurrent",
            "Calendar.current",
            "Calendar.autoupdatingCurrent",
        ],
        Lang::C => &[
            "getenv(",
            "getcwd(",
            "realpath(",
            "secure_getenv(",
            "gethostname(",
            "getlogin(",
            "getlogin_r(",
            "getpid(",
            "getppid(",
            "getuid(",
            "geteuid(",
            "getgid(",
            "getegid(",
            "getgroups(",
            "uname(",
            "sysconf(",
        ],
    }
}

fn clock_and_random(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Ts => &[
            "Date.now(",
            "new Date(",
            "Math.random(",
            "performance.now(",
            "crypto.randomUUID(",
            "crypto.getRandomValues(",
            "crypto.randomBytes(",
            "crypto.randomFillSync(",
            "crypto.randomFill(",
            "crypto.randomInt(",
            "process.hrtime",
            "process.uptime(",
            "Date(",
        ],
        Lang::Python => &[
            "time.time(",
            "time.time_ns(",
            "time.monotonic(",
            "time.monotonic_ns(",
            "time.perf_counter(",
            "time.perf_counter_ns(",
            "time.process_time(",
            "time.process_time_ns(",
            "time.thread_time(",
            "time.thread_time_ns(",
            "time.clock_gettime(",
            "time.clock_gettime_ns(",
            "os.urandom(",
            "datetime.now(",
            "datetime.utcnow(",
            "date.today(",
            "datetime.today(",
            "datetime.datetime.now(",
            "datetime.datetime.utcnow(",
            "datetime.datetime.today(",
            "datetime.date.today(",
            "time.localtime(",
            "time.gmtime(",
            "time.strftime(",
            "time.ctime(",
            "time.asctime(",
            "random.",
            "uuid.uuid",
            "secrets.",
            "tempfile.mkstemp(",
            "tempfile.mkdtemp(",
            "tempfile.mktemp(",
            "tempfile.NamedTemporaryFile(",
            "tempfile.TemporaryDirectory(",
            "tempfile.SpooledTemporaryFile(",
            "os.getrandom(",
        ],
        Lang::Go => &[
            "time.Now(",
            "rand.",
            "time.Since(",
            "time.Until(",
            "os.CreateTemp(",
            "os.MkdirTemp(",
            "ioutil.TempFile(",
            "ioutil.TempDir(",
        ],
        Lang::Java | Lang::Kotlin => &[
            "System.currentTimeMillis(",
            "System.nanoTime(",
            ".now(",
            "Clock.systemUTC(",
            "Clock.systemDefaultZone(",
            "Clock.system(",
            "java.time.Clock.systemUTC(",
            "java.time.Clock.systemDefaultZone(",
            "java.time.Clock.system(",
            "Date()",
            "java.util.Date()",
            "GregorianCalendar()",
            "Calendar.getInstance(",
            "new Random(",
            "Math.random(",
            "UUID.randomUUID(",
            "Random.",
            ".shuffled(",
            ".random(",
            "Collections.shuffle(",
            "ThreadLocalRandom.",
            "SecureRandom(",
            "java.util.Random(",
            "kotlin.random.Random(",
        ],
        Lang::Ruby => &[
            "Time.now",
            "Time.new",
            "Time.current",
            "Date.today",
            "DateTime.now",
            "Process.clock_gettime",
            "rand",
            "Random.",
            "SecureRandom",
            ".shuffle",
            ".sample",
        ],
        Lang::Php => &[
            "time(",
            "date(",
            "rand(",
            "mt_rand(",
            "microtime(",
            "random_int(",
            "uniqid(",
            "tempnam(",
            "shuffle(",
            "str_shuffle(",
            "array_rand(",
            "random_bytes(",
            "password_hash(",
            "lcg_value(",
            "openssl_random_pseudo_bytes(",
            "Randomizer",
            "gmdate(",
            "strftime(",
            "gmstrftime(",
            "idate(",
            "getdate(",
            "localtime(",
            "mktime(",
            "gmmktime(",
            "strtotime(",
            "gettimeofday(",
            "DateTime(",
            "DateTimeImmutable(",
            "date_create(",
            "date_create_immutable(",
            "hrtime(",
        ],
        Lang::Csharp => &[
            "DateTime.Now",
            "DateTime.UtcNow",
            "DateTime.Today",
            "DateTimeOffset.Now",
            "DateTimeOffset.UtcNow",
            "TimeProvider.System.",
            "Random(",
            "Random.",
            "Random ",
            "Random?",
            "RandomNumberGenerator.",
            "RandomNumberGenerator ",
            "Guid.NewGuid",
            "Guid.CreateVersion7",
            "Path.GetRandomFileName(",
            "Path.GetTempFileName(",
            "Environment.TickCount",
            "Stopwatch.GetTimestamp(",
            "Stopwatch.StartNew(",
            "Stopwatch.GetElapsedTime(",
        ],
        Lang::Powershell => &[
            "get-date",
            "get-random",
            "new-guid",
            "[guid]::newguid(",
            "[system.guid]::newguid(",
            "[random]::new(",
            "[system.random]::new(",
            "new-object system.random",
            "[diagnostics.stopwatch]::gettimestamp(",
            "[system.diagnostics.stopwatch]::gettimestamp(",
            "[diagnostics.stopwatch]::startnew(",
            "[system.diagnostics.stopwatch]::startnew(",
            "[system.io.path]::getrandomfilename(",
            "[io.path]::getrandomfilename(",
            "[system.io.path]::gettempfilename(",
            "[io.path]::gettempfilename(",
            "new-temporaryfile",
            "[datetime]::now",
            "[datetime]::utcnow",
            "[datetime]::today",
            "[system.datetime]::now",
            "[system.datetime]::utcnow",
            "[system.datetime]::today",
            "[datetimeoffset]::now",
            "[datetimeoffset]::utcnow",
            "[system.datetimeoffset]::now",
            "[system.datetimeoffset]::utcnow",
        ],
        Lang::Swift => &[
            "Date()",
            "Date.now",
            ".random",
            "UUID()",
            ".randomElement(",
            ".shuffled(",
            "arc4random(",
            "arc4random_uniform(",
            "arc4random_buf(",
            "drand48(",
            "CFAbsoluteTimeGetCurrent(",
            "CACurrentMediaTime(",
            "NSDate()",
            "NSUUID()",
            "DispatchTime.now(",
            "mach_absolute_time(",
            "Date(timeIntervalSinceNow:",
            "Date.timeIntervalSinceReferenceDate",
            "ContinuousClock.now",
            "ContinuousClock().now",
            "SuspendingClock.now",
            "SuspendingClock().now",
            "time(nil)",
            "time(&",
            "rand(",
            "random(",
            "clock_gettime(",
            "clock_gettime_nsec_np(",
            "gettimeofday(",
            ".shuffle(",
            "SystemRandomNumberGenerator(",
        ],
        Lang::C => &[
            "time(",
            "rand(",
            "clock(",
            "clock_gettime(",
            "clock_gettime_nsec_np(",
            "gettimeofday(",
            "timespec_get(",
            "random(",
            "arc4random(",
            "arc4random_uniform(",
            "arc4random_buf(",
            "drand48(",
            "erand48(",
            "lrand48(",
            "nrand48(",
            "mrand48(",
            "jrand48(",
            "rand_r(",
            "getentropy(",
            "getrandom(",
            "mkstemp(",
            "mkdtemp(",
            "mktemp(",
            "tmpnam(",
            "tempnam(",
        ],
    }
}

fn shared_state(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Python => &["global "],
        Lang::Php => &["global ", "static $", "$GLOBALS"],
        Lang::Ruby => &["@", "$"],
        Lang::Powershell => &["$script:", "$global:"],
        _ => &[],
    }
}

fn swift_raw_hashes(lang: Lang, rest: &[u8]) -> usize {
    if lang != Lang::Swift {
        return 0;
    }
    let hashes = rest.iter().take_while(|&&c| c == b'#').count();
    if rest.get(hashes) == Some(&b'"') {
        hashes
    } else {
        0
    }
}

fn block_comment_end(nests: bool, b: &[u8], from: usize) -> Option<usize> {
    let mut level = 1;
    let mut k = from + 2;
    while level > 0 {
        match b.get(k..k + 2)? {
            b"*/" => {
                level -= 1;
                k += 2;
            }
            b"/*" if nests => {
                level += 1;
                k += 2;
            }
            _ => k += 1,
        }
    }
    Some(k)
}

pub fn blank(lang: Lang, code: &str) -> String {
    let b = code.as_bytes();
    let hash = matches!(
        lang,
        Lang::Python | Lang::Ruby | Lang::Php | Lang::Powershell
    );
    let slash = !matches!(lang, Lang::Python | Lang::Ruby | Lang::Powershell);
    let mut out = b.to_vec();
    let blank_range = |out: &mut Vec<u8>, from: usize, to: usize| {
        for byte in out.iter_mut().take(to).skip(from) {
            if *byte != b'\n' && *byte < 0x80 {
                *byte = b' ';
            } else if *byte >= 0x80 {
                *byte = b'?';
            }
        }
    };
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let rest = &b[i..];
        if slash && rest.starts_with(b"//") {
            let end = rest
                .iter()
                .position(|&x| x == b'\n')
                .map_or(b.len(), |p| i + p);
            blank_range(&mut out, i, end);
            i = end;
        } else if slash && rest.starts_with(b"/*") {
            let nests = matches!(lang, Lang::Kotlin | Lang::Swift);
            let end = block_comment_end(nests, b, i).unwrap_or(b.len());
            blank_range(&mut out, i, end);
            i = end;
        } else if lang == Lang::Ts
            && c == b'/'
            && regex_can_start(&out[..i])
            && let Some(end) = regex_end(b, i)
        {
            blank_range(&mut out, i + 1, end - 1);
            i = end;
        } else if lang == Lang::Powershell && rest.starts_with(b"<#") {
            let end = code[i + 2..].find("#>").map_or(b.len(), |p| i + 2 + p + 2);
            blank_range(&mut out, i, end);
            i = end;
        } else if lang == Lang::Ruby
            && (i == 0 || b[i - 1] == b'\n')
            && super::syntax::ruby_block_marker(&code[i..], "=begin")
        {
            let mut end = i;
            for line in code[i..].split_inclusive('\n') {
                let past_open = end > i;
                end += line.len();
                if past_open && super::syntax::ruby_block_marker(line, "=end") {
                    break;
                }
            }
            blank_range(&mut out, i, end);
            i = end;
        } else if hash && c == b'#' && !(lang == Lang::Php && rest.starts_with(b"#[")) {
            let end = rest
                .iter()
                .position(|&x| x == b'\n')
                .map_or(b.len(), |p| i + p);
            blank_range(&mut out, i, end);
            i = end;
        } else if lang == Lang::Powershell && c == b'`' {
            i = (i + 2).min(b.len());
        } else if matches!(c, b'"' | b'\'' | b'`')
            || (lang == Lang::Powershell
                && c == b'@'
                && matches!(rest.get(1), Some(b'"' | b'\''))
                && rest[2..]
                    .iter()
                    .find(|&&c| !matches!(c, b' ' | b'\t' | b'\r'))
                    == Some(&b'\n'))
            || swift_raw_hashes(lang, rest) > 0
        {
            let here_string = c == b'@';
            let hashes = swift_raw_hashes(lang, rest);
            let hashes_at = |k: usize| {
                b.get(k..k + hashes)
                    .is_some_and(|h| h.iter().all(|&x| x == b'#'))
            };
            let open = i + usize::from(here_string) + hashes;
            let c = b[open];
            let csharp_verbatim = lang == Lang::Csharp
                && c == b'"'
                && ((open >= 1 && b[open - 1] == b'@')
                    || (open >= 2 && b[open - 2] == b'@' && b[open - 1] == b'$'));
            let go_raw = lang == Lang::Go && c == b'`';
            let triple = [c; 3];
            let long = b[open..].starts_with(&triple)
                && c != b'`'
                && !csharp_verbatim
                && lang != Lang::Powershell;
            let quote_len = if long { 3 } else { 1 };
            let mut j = open + quote_len;
            let mut kept: Vec<(usize, usize)> = Vec::new();
            while j < b.len() {
                if here_string && b[j - 1] == b'\n' && b[j..].starts_with(&[c, b'@']) {
                    break;
                }
                if lang == Lang::Powershell && c == b'"' && b[j] == b'`' {
                    j += 2;
                    continue;
                }
                if is_brace_interpolated(lang, c, b, open) && b[j..].starts_with(b"{{") {
                    j += 2;
                    continue;
                }
                if let Some(end) = interpolation_end(lang, c, b, open, j) {
                    kept.push((j, end));
                    j = end;
                    continue;
                }
                if here_string {
                    j += 1;
                    continue;
                } else if (csharp_verbatim || lang == Lang::Powershell)
                    && b[j] == c
                    && b.get(j + 1) == Some(&c)
                {
                    j += 2;
                    continue;
                } else if long {
                    if b[j..].starts_with(&triple) && hashes_at(j + 3) {
                        break;
                    }
                } else if ((b[j] == b'\n' || (b[j] == b'\r' && lang == Lang::Java))
                    && c != b'`'
                    && !csharp_verbatim)
                    || (b[j] == c && hashes_at(j + 1))
                {
                    break;
                }
                if b[j] == b'\\'
                    && lang != Lang::Powershell
                    && !go_raw
                    && !csharp_verbatim
                    && hashes_at(j + 1)
                {
                    j += 1 + hashes;
                }
                j += 1;
            }
            let end = j.min(b.len());
            let mut from = open + quote_len;
            for (keep_from, keep_to) in kept {
                blank_range(&mut out, from, keep_from);
                from = keep_to;
            }
            blank_range(&mut out, from, end);
            let close_len = if here_string { 2 } else { quote_len } + hashes;
            i = (end + close_len).min(b.len());
        } else {
            i += 1;
        }
    }
    if lang == Lang::Ruby
        && out.contains(&b'$')
        && let Some(tree) = super::syntax::parse(&tree_sitter_ruby::LANGUAGE.into(), code)
    {
        let mut globals = std::collections::HashSet::new();
        super::syntax::walk(tree.root_node(), |n| {
            if n.kind() == "global_variable" {
                globals.extend(n.byte_range());
            }
        });
        for (at, ch) in out.iter_mut().enumerate() {
            if *ch == b'$' && !globals.contains(&at) {
                *ch = b' ';
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn regex_can_start(before: &[u8]) -> bool {
    let text = before.trim_ascii_end();
    let Some(&last) = text.last() else {
        return true;
    };
    if last.is_ascii_alphanumeric() || matches!(last, b'_' | b'$') {
        let word_start = text
            .iter()
            .rposition(|c| !(c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$')))
            .map_or(0, |p| p + 1);
        return matches!(
            &text[word_start..],
            b"return"
                | b"typeof"
                | b"instanceof"
                | b"in"
                | b"of"
                | b"new"
                | b"delete"
                | b"void"
                | b"throw"
                | b"case"
                | b"do"
                | b"else"
                | b"yield"
                | b"await"
        );
    }
    if text.ends_with(b"++") || text.ends_with(b"--") {
        return false;
    }
    if last == b'!'
        && text[..text.len() - 1]
            .last()
            .is_some_and(|&c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b')' | b']'))
    {
        return false;
    }
    b"(,=:[!&|?{};+-*%<>~^".contains(&last)
}

fn regex_end(b: &[u8], open: usize) -> Option<usize> {
    let mut j = open + 1;
    let mut class = false;
    while j < b.len() {
        match b[j] {
            b'\n' => return None,
            b'\\' => j += 1,
            b'[' => class = true,
            b']' => class = false,
            b'/' if !class => return Some(j + 1),
            _ => {}
        }
        j += 1;
    }
    None
}

fn is_brace_interpolated(lang: Lang, quote: u8, b: &[u8], open: usize) -> bool {
    let before = |n: usize| (open >= n).then(|| b[open - n]);
    match lang {
        Lang::Python if quote == b'"' || quote == b'\'' => {
            let mut k = open;
            while k > 0 && b[k - 1].is_ascii_alphabetic() && open - k < 3 {
                k -= 1;
            }
            b[k..open].iter().any(|x| matches!(x, b'f' | b'F'))
        }
        Lang::Csharp if quote == b'"' => {
            before(1) == Some(b'$')
                || (before(1) == Some(b'@') && before(2) == Some(b'$'))
                || (before(1) == Some(b'$') && before(2) == Some(b'@'))
        }
        _ => false,
    }
}

fn interpolation_end(lang: Lang, quote: u8, b: &[u8], open: usize, at: usize) -> Option<usize> {
    let rest = &b[at..];
    let (code_from, close) = match lang {
        Lang::Kotlin if quote == b'"' && rest.starts_with(b"${") => (at + 2, b'}'),
        Lang::Ts if quote == b'`' && rest.starts_with(b"${") => (at + 2, b'}'),
        Lang::Ruby if quote != b'\'' && rest.starts_with(b"#{") => (at + 2, b'}'),
        Lang::Python | Lang::Csharp if is_brace_interpolated(lang, quote, b, open) => {
            if rest.starts_with(b"{") && !rest.starts_with(b"{{") {
                (at + 1, b'}')
            } else {
                return None;
            }
        }
        Lang::Php if quote == b'"' && rest.starts_with(b"{$") => (at + 1, b'}'),
        Lang::Php if quote == b'"' && rest.starts_with(b"${") => (at + 2, b'}'),
        Lang::Swift if quote == b'"' => {
            let hashes = b[..open].iter().rev().take_while(|&&x| x == b'#').count();
            let opener = rest.get(1..1 + hashes);
            if rest.first() == Some(&b'\\')
                && opener.is_some_and(|h| h.iter().all(|&x| x == b'#'))
                && rest.get(1 + hashes) == Some(&b'(')
            {
                (at + 2 + hashes, b')')
            } else {
                return None;
            }
        }
        Lang::Powershell if quote == b'"' && rest.starts_with(b"$(") => (at + 2, b')'),
        Lang::Powershell
            if quote == b'"'
                && rest.first() == Some(&b'$')
                && rest
                    .get(1)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                && (at == 0 || b[at - 1] != b'`') =>
        {
            let name = rest[1..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b':'))
                .count();
            return Some(at + 1 + name);
        }
        _ => return None,
    };
    let open_bracket = if close == b'}' { b'{' } else { b'(' };
    let slash_comments = matches!(
        lang,
        Lang::Kotlin | Lang::Ts | Lang::Csharp | Lang::Php | Lang::Swift
    );
    let mut depth = 1;
    let mut k = code_from;
    while k < b.len() {
        if slash_comments && b[k] == b'/' && b.get(k + 1) == Some(&b'*') {
            k = block_comment_end(matches!(lang, Lang::Kotlin | Lang::Swift), b, k)?;
            continue;
        }
        if slash_comments && b[k] == b'/' && b.get(k + 1) == Some(&b'/') {
            k += b[k..]
                .iter()
                .position(|&c| c == b'\n')
                .unwrap_or(b.len() - k);
            continue;
        }
        match b[k] {
            q @ (b'"' | b'\'') if q != quote || depth > 0 => {
                k += 1;
                while k < b.len() && b[k] != q && b[k] != b'\n' {
                    if b[k] == b'\\' {
                        k += 1;
                    }
                    k += 1;
                }
            }
            c if c == open_bracket => depth += 1,
            c if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(k + 1);
                }
            }
            b'\n' if quote != b'`' && quote != b'"' => return None,
            _ => {}
        }
        k += 1;
    }
    None
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

const NOW_WITHOUT_ARGUMENTS: &[&str] = &[
    "Time.new",
    "[random]::new(",
    "[system.random]::new(",
    "new-object system.random",
];

const WHOLE_MEMBERS: &[&str] = &[
    "os.Args",
    "sys.argv",
    "sys.orig_argv",
    "sys.executable",
    "time.tzname",
    "time.timezone",
    "time.altzone",
    "time.daylight",
    "FileHandle.standardOutput",
    "FileHandle.standardError",
    "STDOUT",
    "STDERR",
    "$stdout",
    "$stderr",
    "SecureRandom",
    "ARGV",
    "$PROGRAM_NAME",
    "$0",
    "ProcessInfo",
    "CommandLine.arguments",
    "CommandLine.argc",
    "$_ENV",
    "$_SERVER",
    "$pid",
    "$home",
    "$pwd",
    "$pshome",
    "$psscriptroot",
    "$pscommandpath",
    "$GLOBALS",
    "$psculture",
    "$psuiculture",
    "process.pid",
    "process.ppid",
    "process.argv",
    "process.argv0",
    "process.execArgv",
    "process.execPath",
    "process.platform",
    "process.arch",
    "process.version",
    "process.versions",
    "process.memoryUsage",
    "process.cpuUsage",
    "process.resourceUsage",
    "Randomizer",
    "ContinuousClock.now",
    "ContinuousClock().now",
    "SuspendingClock.now",
    "SuspendingClock().now",
    "Date.timeIntervalSinceReferenceDate",
    "TimeZone.current",
    "TimeZone.autoupdatingCurrent",
    "Locale.current",
    "Locale.autoupdatingCurrent",
    "Calendar.current",
    "Calendar.autoupdatingCurrent",
];

const RUBY_CALLS_WITH_ARGUMENTS: &[&str] = &["p"];

fn ruby_call_with_arguments(before: &str, rest: &str) -> bool {
    let spaced = rest.trim_start_matches([' ', '\t']);
    let word = spaced.split(|c: char| !is_ident(c)).next();
    !after_def(before)
        && !before.ends_with('@')
        && word != Some("in")
        && (passes_arguments(Lang::Ruby, rest)
            || (spaced.len() < rest.len() && spaced.starts_with('@')))
}

fn passes_arguments(lang: Lang, rest: &str) -> bool {
    let mut spaced = rest.trim_start_matches([' ', '\t']);
    if lang == Lang::Powershell {
        while let Some(next) = spaced
            .strip_prefix("`\n")
            .or_else(|| spaced.strip_prefix("`\r\n"))
        {
            spaced = next.trim_start_matches([' ', '\t']);
        }
        if let Some(array) = spaced.strip_prefix("@(") {
            return !array.trim_start().starts_with(')');
        }
    }
    if let Some(inside) = spaced.strip_prefix('(') {
        let inside = inside.trim_start();
        return !inside.starts_with(')') && !inside.starts_with("in:");
    }
    if spaced.len() == rest.len() || spaced.starts_with("in:") {
        return false;
    }
    if let Some(after) = spaced.strip_prefix('-') {
        return after.starts_with(|c: char| !c.is_whitespace());
    }
    let word: String = spaced.chars().take_while(|&c| is_ident(c)).collect();
    if matches!(
        word.as_str(),
        "if" | "unless" | "and" | "or" | "do" | "then" | "while" | "until" | "rescue" | "end"
    ) {
        return false;
    }
    spaced.starts_with(|c: char| is_ident(c) || matches!(c, '"' | '\'' | ':' | '-' | '['))
}

fn call_name(needle: &str) -> &str {
    needle
        .strip_suffix('(')
        .filter(|name| !name.is_empty())
        .unwrap_or(needle)
}

fn call_args(rest: &str) -> Option<&str> {
    rest.trim_start_matches([' ', '\t']).strip_prefix('(')
}

fn ends_with_member_dot(lang: Lang, before: &str) -> bool {
    lang != Lang::Php && before.ends_with('.') && !(lang == Lang::Kotlin && before.ends_with(".."))
}

fn find_all<'a>(lang: Lang, hay: &'a str, needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    find_all_in_prefix(lang, hay, needle, hay.len(), true)
}

fn find_all_in_prefix<'a>(
    lang: Lang,
    hay: &'a str,
    needle: &'a str,
    prefix_len: usize,
    exempt_library_namespace: bool,
) -> impl Iterator<Item = usize> + 'a {
    let ends_ident = needle.chars().next_back().is_some_and(is_ident);
    let method = needle.starts_with('.') && ends_ident;
    let ruby_member =
        lang == Lang::Ruby && !needle.starts_with('.') && needle.contains('.') && ends_ident;
    let now = NOW_WITHOUT_ARGUMENTS.contains(&needle);
    let bare = lang == Lang::Ruby && RUBY_BARE_CALLS.contains(&needle);
    let with_arguments = lang == Lang::Ruby && RUBY_CALLS_WITH_ARGUMENTS.contains(&needle);
    let (search, call_open) = match needle.strip_suffix('(') {
        Some(stem) if !stem.is_empty() => (stem, true),
        _ => (needle, false),
    };
    let whole = WHOLE_MEMBERS.contains(&needle);
    let powershell_variable = lang == Lang::Powershell && whole && needle.starts_with('$');
    let powershell_cmdlet =
        lang == Lang::Powershell && ends_ident && !needle.starts_with('$') && needle.contains('-');
    hay[..prefix_len]
        .match_indices(search)
        .filter_map(move |(i, _)| {
            if lang == Lang::Java && needle == "GregorianCalendar()" {
                let prefix = hay[..i].strip_suffix("java.util.").unwrap_or(&hay[..i]);
                if !prefix
                    .trim_end()
                    .strip_suffix("new")
                    .is_some_and(|s| !s.ends_with(is_ident))
                {
                    return None;
                }
            }
            let before = hay[..i].chars().next_back();
            let first = needle.chars().next().unwrap_or(' ');
            let spread = hay[..i].ends_with("...");
            let kernel = lang == Lang::Ruby
                && hay[..i].strip_suffix("Kernel.").is_some_and(|head| {
                    !head
                        .chars()
                        .next_back()
                        .is_some_and(|c| is_ident(c) || c == '.')
                });
            let is_inside_braced_var = lang == Lang::Powershell
                && !needle.starts_with('$')
                && hay[..i]
                    .rfind("${")
                    .is_some_and(|open| !hay[open + 2..i].contains('}'));
            let powershell_cmdlet_for_match = powershell_cmdlet && !is_inside_braced_var;
            let continues = (before.is_some_and(|c| {
                (is_ident(first) && (is_ident(c) || (powershell_cmdlet_for_match && c == '-')))
                    || ends_with_member_dot(lang, &hay[..i])
            }) && !spread
                && !kernel
                || after_member_operator(lang, &hay[..i]))
                && !(exempt_library_namespace
                    && (after_system_namespace(&hay[..i], whole)
                        || after_jvm_package(lang, &hay[..i], needle)));
            let rest = &hay[i + search.len()..];
            let call_ok = !call_open || rest.trim_start_matches([' ', '\t']).starts_with('(');
            let php_callable = lang == Lang::Php
                && call_open
                && rest
                    .trim_start_matches([' ', '\t'])
                    .strip_prefix('(')
                    .map(str::trim_start)
                    .and_then(|args| args.strip_prefix("..."))
                    .is_some_and(|tail| {
                        let mut tail = tail.trim_start();
                        let mut closed = false;
                        while let Some(after) = tail.strip_prefix(')') {
                            closed = true;
                            tail = after.trim_start();
                        }
                        closed && !tail.starts_with('(')
                    });
            let ruby_suffix = rest.starts_with(is_ident)
                || rest.starts_with('?')
                || (rest.starts_with('!') && !rest.starts_with("!=") && !rest.starts_with("!~"));
            let longer_name = rest.starts_with(|c| {
                (is_ident(c) && !(powershell_variable && c == '$'))
                    || (powershell_cmdlet_for_match && c == '-')
            });
            let longer = ((method || now || whole || powershell_cmdlet_for_match) && longer_name)
                || ((ruby_member || with_arguments) && ruby_suffix);
            let fixed = (now && passes_arguments(lang, rest))
                || (with_arguments && !ruby_call_with_arguments(&hay[..i], rest));
            let not_call = bare
                && (ruby_suffix
                    || (rest.starts_with(':') && !rest.starts_with("::"))
                    || (before == Some(':')
                        && !hay[..i].ends_with("::")
                        && !rest.starts_with('('))
                    || matches!(before, Some('@' | '$'))
                    || after_def(&hay[..i]));
            let captured_write = lang == Lang::Ruby
                && needle == "$"
                && rest.strip_prefix("stdout").is_some_and(|s| {
                    let suffix = s.trim_start();
                    suffix.starts_with("<<")
                        || suffix.strip_prefix('.').is_some_and(|tail| {
                            let call = tail.trim_start();
                            ["puts", "print", "printf", "write", "putc"]
                                .iter()
                                .any(|method| {
                                    call.strip_prefix(method).is_some_and(|args| {
                                        args.is_empty()
                                            || args.starts_with(char::is_whitespace)
                                            || args.starts_with(['(', ';', ')', ',', ']', '}'])
                                    })
                                })
                        })
                });
            ((!continues || needle.starts_with('$'))
                && !captured_write
                && call_ok
                && !php_callable
                && !longer
                && !fixed
                && !not_call
                && !is_inside_braced_var)
                .then_some(i)
        })
}

fn after_def(before: &str) -> bool {
    let code = before.trim_end_matches([' ', '\t']);
    code.len() < before.len()
        && code.strip_suffix("def").is_some_and(|head| {
            !head
                .chars()
                .next_back()
                .is_some_and(|c| is_ident(c) || c == '.')
        })
}

const RUBY_BARE_CALLS: &[&str] = &["rand"];

fn after_member_operator(lang: Lang, before: &str) -> bool {
    let before = before.trim_end();
    if lang == Lang::Python && before.ends_with('.') && !before.ends_with("...") {
        return true;
    }
    if let Some(head) = before.strip_suffix("->") {
        let code = head.trim_end();
        let gap = &head[code.len()..];
        return code.is_empty() || gap.is_empty() || gap.contains('\n');
    }
    let Some(head) = before.strip_suffix("::") else {
        return false;
    };
    if lang == Lang::Ruby && (head.is_empty() || head.ends_with(char::is_whitespace)) {
        return false;
    }
    let head = head.trim_end();
    if lang == Lang::Php {
        return !head.is_empty();
    }
    let start = head
        .char_indices()
        .rev()
        .take_while(|&(_, c)| is_ident(c))
        .last()
        .map_or(head.len(), |(i, _)| i);
    let owner = &head[start..];
    !owner.is_empty() && !matches!(owner, "global" | "Kernel" | "Random")
}
const SYSTEM_NAMESPACES: &[&str] = &[
    "System.IO.",
    "System.Diagnostics.",
    "System.Globalization.",
    "System.Net.",
    "System.",
];

fn after_system_namespace(before: &str, whole_member: bool) -> bool {
    if whole_member {
        return false;
    }
    SYSTEM_NAMESPACES.iter().any(|ns| {
        before.strip_suffix(ns).is_some_and(|head| {
            head.strip_suffix("global::").is_some()
                || !head
                    .chars()
                    .next_back()
                    .is_some_and(|c| is_ident(c) || c == '.' || c == ':')
        })
    })
}

const JVM_PACKAGES: &[(&str, &str)] = &[
    ("System.", "java.lang."),
    ("Runtime.", "java.lang."),
    ("ProcessHandle.", "java.lang."),
    ("Math.", "java.lang."),
    ("InetAddress.", "java.net."),
    ("Charset.", "java.nio.charset."),
    ("ZoneId.", "java.time."),
    ("Clock.", "java.time."),
    ("Locale.", "java.util."),
    ("TimeZone.", "java.util."),
    ("UUID.", "java.util."),
    ("GregorianCalendar()", "java.util."),
    ("Calendar.getInstance(", "java.util."),
    ("Collections.", "java.util."),
    ("ThreadLocalRandom.", "java.util.concurrent."),
    ("SecureRandom(", "java.security."),
    ("Arrays.", "java.util."),
    ("Random.", "kotlin.random."),
    ("Random.", "java.util."),
    ("print(", "kotlin.io."),
    ("println(", "kotlin.io."),
];

fn after_jvm_package(lang: Lang, before: &str, needle: &str) -> bool {
    matches!(lang, Lang::Java | Lang::Kotlin)
        && JVM_PACKAGES.iter().any(|(class, package)| {
            needle.starts_with(class)
                && before.strip_suffix(package).is_some_and(|head| {
                    !head.ends_with(is_ident) && !ends_with_member_dot(lang, head)
                })
        })
}

fn assigns(after: &str, lang: Lang) -> bool {
    let a = after.trim_start_matches([' ', '\t']);
    let mut chars = a.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let second = chars.next();
    match first {
        '=' => !matches!(second, Some('=' | '>' | '~')),
        '+' | '-' => matches!(second, Some('=')) || second == Some(first),
        '*' | '/' | '%' | '|' | '&' | '^' => second == Some('='),
        '<' | '>' => {
            a.starts_with("<<=")
                || a.starts_with(">>=")
                || (lang == Lang::Ruby && a.starts_with("<<"))
        }
        ':' => lang == Lang::Go && second == Some('='),
        _ => false,
    }
}

fn declares_local(code: &str, name: &str) -> bool {
    ["val ", "var "].iter().any(|keyword| {
        let declaration = format!("{keyword}{name}");
        find_all(Lang::Kotlin, code, &declaration)
            .any(|at| !code[at + declaration.len()..].starts_with(is_ident))
    })
}

fn after_brackets(s: &str) -> Option<&str> {
    let mut depth = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[i + 1..]);
                }
            }
            _ => {}
        }
    }
    None
}

fn mutated_param(lang: Lang, params: &[&str], code: &str) -> Option<String> {
    mutation(lang, params, code, false, HelperMode::Snippet)
}

fn through_rest_copy(after: &str) -> Option<&str> {
    let after = after.trim_start();
    let tail = if let Some(member) = after.strip_prefix('.') {
        member.trim_start().trim_start_matches(is_ident)
    } else if after.starts_with('[') {
        after_brackets(after)?
    } else {
        return None;
    };
    let tail = tail.trim_start();
    tail.starts_with(['.', '[']).then_some(tail)
}

#[derive(Default)]
pub(super) struct JdkHelpers {
    owners: HashMap<&'static str, bool>,
    wildcard: bool,
}

impl JdkHelpers {
    pub(super) fn import(&mut self, path: &str) {
        if path == "java.util.*" {
            self.wildcard = true;
        } else if let Some((package, name)) = path.rsplit_once('.') {
            for owner in ["Arrays", "Collections"] {
                if name == owner {
                    self.owners.insert(owner, package == "java.util");
                }
            }
        }
    }

    pub(super) fn add_imports(&self, names: &mut HashMap<String, String>) {
        for owner in ["Arrays", "Collections"] {
            if self.owners.get(owner).copied().unwrap_or(self.wildcard) {
                names
                    .entry(owner.to_owned())
                    .or_insert_with(|| format!("java.util.{owner}"));
            }
        }
    }
}

fn jvm_mutation_target(lang: Lang, args: &str) -> Option<&str> {
    let mut arg = args.trim_start();
    let mut depth = 0;
    while let Some(tail) = arg.strip_prefix('(') {
        arg = tail.trim_start();
        if lang == Lang::Java
            && !arg.starts_with('(')
            && let Some((ty, value)) = arg.split_once(')')
            && ty.trim_end().ends_with(']')
            && ty
                .chars()
                .all(|c| is_ident(c) || c.is_whitespace() || matches!(c, '.' | '[' | ']'))
            && (value.trim_start().starts_with(is_ident) || value.trim_start().starts_with('('))
        {
            arg = value.trim_start();
            continue;
        }
        depth += 1;
    }
    let mut tail = arg.trim_start_matches(is_ident);
    let name = &arg[..arg.len() - tail.len()];
    loop {
        tail = tail.trim_start();
        if lang == Lang::Kotlin
            && let Some(rest) = tail.strip_prefix("!!")
        {
            tail = rest;
        } else if depth > 0 {
            tail = tail.strip_prefix(')')?;
            depth -= 1;
        } else {
            return (!name.is_empty() && tail.starts_with([',', ')'])).then_some(name);
        }
    }
}

pub(super) const GO_MUTATING_CALLS: &[(Lang, &str)] = &[
    (Lang::Go, "sort.Ints("),
    (Lang::Go, "sort.Strings("),
    (Lang::Go, "sort.Float64s("),
    (Lang::Go, "sort.Slice("),
    (Lang::Go, "sort.SliceStable("),
    (Lang::Go, "sort.Sort("),
    (Lang::Go, "sort.Stable("),
    (Lang::Go, "slices.Sort("),
    (Lang::Go, "slices.SortFunc("),
    (Lang::Go, "slices.SortStableFunc("),
    (Lang::Go, "slices.Reverse("),
    (Lang::Go, "slices.Delete("),
    (Lang::Go, "slices.DeleteFunc("),
    (Lang::Go, "slices.Compact("),
    (Lang::Go, "slices.CompactFunc("),
    (Lang::Go, "maps.Copy("),
    (Lang::Go, "maps.DeleteFunc("),
    (Lang::Go, "maps.Insert("),
    (Lang::Go, "copy("),
    (Lang::Go, "delete("),
    (Lang::Go, "clear("),
];

#[derive(Clone, Copy, PartialEq)]
enum HelperMode {
    Snippet,
    QualifiedJvm,
    ParsedGo,
}

fn mutation(
    lang: Lang,
    params: &[&str],
    code: &str,
    rest_copy: bool,
    helpers: HelperMode,
) -> Option<String> {
    let sigil = matches!(lang, Lang::Php | Lang::Powershell);
    let fold = lang == Lang::Powershell;
    let hay = if fold {
        code.to_ascii_lowercase()
    } else {
        code.to_string()
    };
    for &p in params {
        if p.is_empty() {
            continue;
        }
        let name = if sigil { p.trim_start_matches('$') } else { p };
        let needle = match (sigil, fold) {
            (true, true) => format!("${}", name.to_ascii_lowercase()),
            (true, false) => format!("${name}"),
            (false, _) => name.to_string(),
        };
        let found = |what: String| Some(format!("mutates its argument `{p}` in place ({what})"));
        for at in find_all_in_prefix(lang, &hay, &needle, hay.len(), false) {
            let after = &hay[at + needle.len()..];
            if after.chars().next().is_some_and(is_ident) {
                continue;
            }
            let after = if rest_copy {
                let Some(nested) = through_rest_copy(after) else {
                    continue;
                };
                nested
            } else {
                after
            };
            let member = after
                .strip_prefix('.')
                .or_else(|| after.strip_prefix("->"))
                .or_else(|| after.strip_prefix("?."));
            if let Some(m) = member {
                let end = m.find(|c: char| !is_ident(c)).unwrap_or(m.len());
                let method = &m[..end];
                let tail = m[end..].trim_start_matches([' ', '\t']);
                let lambda = lang == Lang::Kotlin && tail.trim_start().starts_with('{');
                if call_args(tail).is_some() || lambda || tail.starts_with('!') {
                    let lower = method.to_ascii_lowercase();
                    let ruby_pure = lang == Lang::Ruby
                        && matches!(
                            lower.as_str(),
                            "sort"
                                | "reverse"
                                | "set"
                                | "write"
                                | "sortby"
                                | "shuffle"
                                | "swap"
                                | "remove"
                        );
                    if (MUTATORS.contains(&lower.as_str()) && !ruby_pure)
                        || library_mutators(lang).contains(&method)
                        || (lang == Lang::Kotlin && JVM_MUTATORS.contains(&method))
                        || (lang == Lang::Ruby && tail.starts_with('!'))
                        || (lower.starts_with("set") && method.len() > 3 && lang != Lang::Ts)
                        || (lang == Lang::Ts
                            && method.starts_with("set")
                            && method[3..].starts_with(|c: char| c.is_ascii_uppercase()))
                    {
                        return found(format!(".{method}()"));
                    }
                } else if assigns(tail, lang) {
                    return found(format!("assigns `{method}`"));
                }
                let mut rest = tail;
                while let Some(r) = rest.strip_prefix('.') {
                    let e = r.find(|c: char| !is_ident(c)).unwrap_or(r.len());
                    rest = &r[e..];
                }
                if rest.len() != tail.len() && assigns(rest, lang) {
                    return found("assigns a field".into());
                }
                if let Some(rest) = rest
                    .starts_with('[')
                    .then(|| after_brackets(rest))
                    .flatten()
                    && assigns(rest, lang)
                {
                    return found("assigns an element".into());
                }
            } else if helpers != HelperMode::ParsedGo
                && after.starts_with('[')
                && let Some(rest) = after_brackets(after)
                && assigns(rest, lang)
            {
                return found("assigns an element".into());
            } else if lang == Lang::Ruby
                && assigns(after, lang)
                && after.trim_start().starts_with("<<")
            {
                return found("`<<`".into());
            } else if lang == Lang::Kotlin
                && !declares_local(&hay, name)
                && let Some(op) = ["+=", "-="]
                    .into_iter()
                    .find(|op| after.trim_start_matches([' ', '\t']).starts_with(op))
            {
                return found(format!("`{op}`"));
            }
        }
        for pat in [format!("del {needle}"), format!("delete {needle}")] {
            if find_all(lang, &hay, &pat).any(|at| {
                let after = &hay[at + pat.len()..];
                !after.starts_with(is_ident) && (!rest_copy || through_rest_copy(after).is_some())
            }) {
                return found("deletes from it".into());
            }
        }
    }
    const FUNCTIONS: &[(Lang, &str)] = &[
        (Lang::Java, "Collections.sort("),
        (Lang::Java, "Collections.reverse("),
        (Lang::Java, "Collections.shuffle("),
        (Lang::Java, "Collections.swap("),
        (Lang::Java, "Collections.fill("),
        (Lang::Java, "Arrays.sort("),
        (Lang::Java, "Arrays.fill("),
        (Lang::Java, "Arrays.setAll("),
        (Lang::Java, "Arrays.parallelSort("),
        (Lang::Java, "Arrays.parallelSetAll("),
        (Lang::Java, "Arrays.parallelPrefix("),
        (Lang::Java, "Collections.rotate("),
        (Lang::Kotlin, "Collections.sort("),
        (Lang::Kotlin, "Collections.reverse("),
        (Lang::Kotlin, "Collections.shuffle("),
        (Lang::Kotlin, "Collections.swap("),
        (Lang::Kotlin, "Collections.fill("),
        (Lang::Kotlin, "Arrays.sort("),
        (Lang::Kotlin, "Arrays.fill("),
        (Lang::Kotlin, "Arrays.setAll("),
        (Lang::Kotlin, "Arrays.parallelSort("),
        (Lang::Kotlin, "Arrays.parallelSetAll("),
        (Lang::Kotlin, "Arrays.parallelPrefix("),
        (Lang::Kotlin, "Collections.rotate("),
        (Lang::Php, "array_push("),
        (Lang::Php, "array_pop("),
        (Lang::Php, "array_shift("),
        (Lang::Php, "array_unshift("),
        (Lang::Php, "array_splice("),
        (Lang::Php, "sort("),
        (Lang::Php, "rsort("),
        (Lang::Php, "usort("),
        (Lang::Php, "ksort("),
        (Lang::Php, "shuffle("),
        (Lang::Csharp, "Array.Sort("),
        (Lang::Csharp, "Array.Reverse("),
        (Lang::Csharp, "Array.Fill("),
        (Lang::Csharp, "Array.Copy("),
    ];
    let calls = if lang == Lang::Go && helpers != HelperMode::ParsedGo {
        GO_MUTATING_CALLS
    } else {
        FUNCTIONS
    };
    for (_, f) in calls.iter().filter(|(l, _)| *l == lang) {
        let name = call_name(f);
        for at in find_all(lang, code, f) {
            let Some(args) = call_args(&code[at + name.len()..]) else {
                continue;
            };
            let first = if matches!(lang, Lang::Java | Lang::Kotlin) {
                if helpers == HelperMode::QualifiedJvm && !code[..at].ends_with("java.util.") {
                    continue;
                }
                let Some(name) = jvm_mutation_target(lang, args) else {
                    continue;
                };
                name
            } else {
                let arg = args.trim_start().trim_start_matches('&');
                &arg[..arg.len() - arg.trim_start_matches(is_ident).len()]
            };
            if let Some(p) = params.iter().find(|p| {
                !p.is_empty()
                    && if sigil {
                        p.trim_start_matches('$') == first.trim_start_matches('$')
                    } else {
                        **p == first
                    }
            }) {
                return Some(format!(
                    "mutates its argument `{p}` in place ({})",
                    f.trim_end_matches('(')
                ));
            }
        }
    }
    None
}

pub fn observes(lang: Lang) -> bool {
    matches!(
        lang,
        Lang::Ts
            | Lang::Python
            | Lang::Ruby
            | Lang::Go
            | Lang::Java
            | Lang::Php
            | Lang::Csharp
            | Lang::Kotlin
    )
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Observed {
    pub mutates: Vec<String>,
    pub prints: bool,
}

fn stdout_printers(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Ts => &[
            "console.log(",
            "console.info(",
            "console.debug(",
            "console.dir(",
            "console.dirxml(",
            "process.stdout.write(",
        ],
        Lang::Python => &["print(", "sys.stdout.write("],
        Lang::Ruby => &[
            "puts ", "puts(", "print ", "print(", "printf ", "printf(", "putc ", "putc(", "p",
            "pp ", "pp(", "$stdout",
        ],
        Lang::Go => &["fmt.Print"],
        Lang::Java => &["System.out."],
        Lang::Kotlin => &["println(", "print(", "System.out."],
        Lang::Csharp => &["Console.Write", "Console.Out."],
        Lang::Php => &[
            "echo ",
            "print ",
            "print(",
            "printf(",
            "vprintf(",
            "var_dump(",
            "print_r(",
        ],
        _ => &[],
    }
}

fn jvm_print_references(lang: Lang, code: &str) -> impl Iterator<Item = &'static str> {
    static REFERENCE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(concat!(
            r"(?:java\s*\.\s*lang\s*\.\s*)?",
            r"(?:Throwable\s*::\s*(printStackTrace)|",
            r"System\s*\.\s*(out|err)\s*::\s*(?:println|printf|print|format|append|writeBytes|write))",
        )).unwrap()
    });
    let jvm = matches!(lang, Lang::Java | Lang::Kotlin) && code.contains("::");
    jvm.then(|| REFERENCE.captures_iter(code))
        .into_iter()
        .flatten()
        .filter_map(move |hit| {
            let matched = hit.get(0)?;
            let before = &code[..matched.start()];
            if before.ends_with(is_ident)
                || before.trim_end().ends_with('.')
                || code[matched.end()..].starts_with(is_ident)
            {
                return None;
            }
            match hit.get(2).map(|stream| stream.as_str()) {
                Some("out") => Some("System.out"),
                Some("err") => Some("System.err"),
                _ => Some("printStackTrace"),
            }
        })
}

fn call_text(code: &str, at: usize) -> &str {
    let rest = &code[at..];
    let mut depth = 0usize;
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return &rest[..=i];
                }
            }
            _ => {}
        }
    }
    rest
}

pub fn observed(lang: Lang, params: &[&str], code: &str) -> Observed {
    observed_with_rest(lang, params, code, &[], false)
}

pub(crate) fn observed_with_rest(
    lang: Lang,
    params: &[&str],
    code: &str,
    copies: &[String],
    qualified_helpers: bool,
) -> Observed {
    let helpers = if qualified_helpers {
        HelperMode::QualifiedJvm
    } else {
        HelperMode::Snippet
    };
    observed_in(lang, params, code, copies, helpers)
}

pub(super) fn observed_go_export(params: &[&str], code: &str) -> Observed {
    observed_in(Lang::Go, params, code, &[], HelperMode::ParsedGo)
}

fn observed_in(
    lang: Lang,
    params: &[&str],
    code: &str,
    copies: &[String],
    helpers: HelperMode,
) -> Observed {
    if !observes(lang) {
        return Observed::default();
    }
    let code = blank(lang, code);
    let params: &[&str] = if lang == Lang::Php { &[] } else { params };
    let mutates = params
        .iter()
        .filter(|p| {
            !p.is_empty()
                && mutation(
                    lang,
                    &[**p],
                    &code,
                    copies.iter().any(|name| name == **p),
                    helpers,
                )
                .is_some()
        })
        .map(|p| (*p).to_string())
        .collect();
    let prints = stdout_printers(lang)
        .iter()
        .any(|p| find_all(lang, &code, p).any(|at| !writes_elsewhere(lang, call_text(&code, at))))
        || jvm_print_references(lang, &code).any(|p| p == "System.out");
    Observed { mutates, prints }
}

fn writes_elsewhere(lang: Lang, call: &str) -> bool {
    lang == Lang::Python
        && call.strip_prefix("print").and_then(call_args).is_some()
        && call.contains("file=")
}

pub fn reason(lang: Lang, params: &[&str], code: &str) -> Option<String> {
    reason_with(lang, params, code, false)
}

fn powershell_time_only(raw: &str, code: &str) -> Option<String> {
    powershell_time_only_at(raw, code)
        .into_iter()
        .next()
        .map(|(_, what)| what)
}

fn powershell_time_only_at(raw: &str, code: &str) -> Vec<(usize, String)> {
    let mut hits = Vec::new();
    let gap = |c: char| c.is_whitespace() || c == '`';
    let ws = |s: &str| s.trim_start_matches(gap).len();
    for ty in ["[system.datetime]", "[datetime]"] {
        for (i, _) in code.match_indices(ty) {
            let after = &code[i + ty.len()..];
            let spaced = &after[after.len() - ws(after)..];
            let (what, exact, rest) = match spaced.strip_prefix("::") {
                Some(member) => {
                    let member = &member[member.len() - ws(member)..];
                    let name: String = member.chars().take_while(|&c| is_ident(c)).collect();
                    if name != "parse" && name != "parseexact" {
                        continue;
                    }
                    let tail = &member[name.len()..];
                    let Some(args) = tail[tail.len() - ws(tail)..].strip_prefix('(') else {
                        continue;
                    };
                    (
                        format!("{ty}::{name}"),
                        name == "parseexact",
                        &args[args.len() - ws(args)..],
                    )
                }
                None => (ty.to_string(), false, spaced),
            };
            let Some((value, after_value)) = literal_at(raw, code, rest) else {
                continue;
            };
            if what.contains("::") {
                let mut depth = 1;
                let end = after_value
                    .find(|c| {
                        match c {
                            '(' => depth += 1,
                            ')' => depth -= 1,
                            _ => {}
                        }
                        depth == 0
                    })
                    .unwrap_or(after_value.len());
                if after_value[..end].contains("nocurrentdatedefault") {
                    continue;
                }
            }
            let time_only = if exact {
                let next = after_value
                    .trim_start_matches(gap)
                    .strip_prefix(',')
                    .map(|r| &r[r.len() - ws(r)..]);
                let double = next.is_some_and(|r| r.starts_with('"'));
                match next.and_then(|r| literal_at(raw, code, r)) {
                    Some((format, after_format))
                        if after_format.trim_start_matches(gap).starts_with([',', ')']) =>
                    {
                        if double {
                            powershell_unescape(format).is_some_and(|f| is_time_only_format(&f))
                        } else {
                            is_time_only_format(format)
                        }
                    }
                    Some(_) => false,
                    None => is_time_only(value),
                }
            } else {
                is_time_only(value)
            };
            if time_only {
                hits.push((i, what));
            }
        }
    }
    hits
}

fn names_no_current_date(segment: &str) -> bool {
    const NAME: &str = "NoCurrentDateDefault";
    segment.match_indices(NAME).any(|(at, _)| {
        let before = segment[..at].chars().next_back();
        let after = segment[at + NAME.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
            && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn csharp_time_only(raw: &str, code: &str) -> Option<String> {
    let ws = |s: &str| s.trim_start_matches(char::is_whitespace).len();
    for ty in ["DateTime", "DateTimeOffset"] {
        for member in ["Parse", "ParseExact"] {
            let needle = format!("{ty}.{member}(");
            for at in find_all(Lang::Csharp, code, &needle) {
                let after = &code[at + needle.len()..];
                let args = &after[after.len() - ws(after)..];
                let Some((value, after_value)) = literal_at(raw, code, args) else {
                    continue;
                };
                if !after_value
                    .trim_start_matches(char::is_whitespace)
                    .starts_with([',', ')'])
                {
                    continue;
                }
                let mut depth = 1;
                let end = after_value
                    .find(|c| {
                        match c {
                            '(' => depth += 1,
                            ')' => depth -= 1,
                            _ => {}
                        }
                        depth == 0
                    })
                    .unwrap_or(after_value.len());
                if names_no_current_date(&after_value[..end]) {
                    continue;
                }
                let time_only = if member == "ParseExact" {
                    let next = after_value
                        .trim_start_matches(char::is_whitespace)
                        .strip_prefix(',')
                        .map(|r| &r[r.len() - ws(r)..]);
                    match next.and_then(|r| literal_at(raw, code, r)) {
                        Some((format, after_format))
                            if after_format
                                .trim_start_matches(char::is_whitespace)
                                .starts_with([',', ')']) =>
                        {
                            csharp_unescape(format).is_some_and(|f| is_time_only_format(&f))
                        }
                        Some(_) => false,
                        None => is_time_only(value),
                    }
                } else {
                    is_time_only(value)
                };
                if time_only {
                    return Some(format!("{ty}.{member}"));
                }
            }
        }
    }
    None
}

fn csharp_unescape(body: &str) -> Option<String> {
    let mut units: Vec<u16> = Vec::with_capacity(body.len());
    let mut chars = body.chars();
    let hex = |chars: &mut std::str::Chars, min: usize, max: usize| {
        let digits: String = chars
            .clone()
            .take(max)
            .take_while(char::is_ascii_hexdigit)
            .collect();
        if digits.len() < min {
            return None;
        }
        for _ in 0..digits.len() {
            chars.next();
        }
        u32::from_str_radix(&digits, 16).ok()
    };
    let push = |units: &mut Vec<u16>, c: char| {
        let mut buf = [0; 2];
        units.extend_from_slice(c.encode_utf16(&mut buf));
    };
    while let Some(c) = chars.next() {
        if c != '\\' {
            push(&mut units, c);
            continue;
        }
        match chars.next()? {
            'u' => units.push(u16::try_from(hex(&mut chars, 4, 4)?).ok()?),
            'x' => units.push(u16::try_from(hex(&mut chars, 1, 4)?).ok()?),
            'U' => push(&mut units, char::from_u32(hex(&mut chars, 8, 8)?)?),
            c => push(
                &mut units,
                match c {
                    '\'' => '\'',
                    '"' => '"',
                    '\\' => '\\',
                    '0' => '\0',
                    'a' => '\u{7}',
                    'b' => '\u{8}',
                    'e' => '\u{1b}',
                    'f' => '\u{c}',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'v' => '\u{b}',
                    _ => return None,
                },
            ),
        }
    }
    String::from_utf16(&units).ok()
}

fn powershell_unescape(body: &str) -> Option<String> {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c == '$' {
            return None;
        }
        if c != '`' {
            out.push(c);
            continue;
        }
        out.push(match chars.next()? {
            'u' => {
                if chars.next()? != '{' {
                    return None;
                }
                let digits: String = chars.by_ref().take_while(|&c| c != '}').collect();
                char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?
            }
            '0' => '\0',
            'a' => '\u{7}',
            'b' => '\u{8}',
            'e' => '\u{1b}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'v' => '\u{b}',
            c => c,
        });
    }
    Some(out)
}

fn literal_at<'a>(raw: &'a str, code: &'a str, rest: &'a str) -> Option<(&'a str, &'a str)> {
    let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let open = code.len() - rest.len() + 1;
    let len = code[open..].find(quote)?;
    Some((raw.get(open..open + len)?, &code[open + len + 1..]))
}

fn is_time_only(text: &str) -> bool {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let month = text
        .split(|c: char| !c.is_ascii_alphabetic())
        .map(str::to_ascii_lowercase)
        .any(|word| MONTHS.iter().any(|m| word.starts_with(m)));
    if month {
        return false;
    }
    let b = text.trim().as_bytes();
    let date_mark = b.windows(3).any(|w| {
        w[0].is_ascii_digit() && matches!(w[1], b'-' | b'/' | b'.') && w[2].is_ascii_digit()
    });
    let compact_date = b.split(|c| !c.is_ascii_digit()).any(|run| run.len() >= 6);
    if date_mark || compact_date || !b.iter().any(u8::is_ascii_digit) {
        return false;
    }
    let meridiem = text
        .split(|c: char| !c.is_ascii_alphabetic())
        .any(|word| matches!(word.to_ascii_lowercase().as_str(), "am" | "pm"));
    b.contains(&b':') || meridiem
}

fn is_time_only_format(format: &str) -> bool {
    if format.encode_utf16().count() == 1 {
        return matches!(format, "t" | "T");
    }
    if format.is_empty() {
        return false;
    }
    let mut fields = String::new();
    let mut quote = None;
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(_), '\\') => {
                if chars.next().is_none() {
                    return false;
                }
            }
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '%') if matches!(chars.clone().next(), None | Some('%')) => return false,
            (None, '\\') => {
                if chars.next().is_none() {
                    return false;
                }
            }
            (None, c) if c.is_ascii_alphabetic() => fields.push(c),
            _ => {}
        }
    }
    quote.is_none() && !fields.contains(['d', 'M', 'y', 'g'])
}

fn squeeze_static_members(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("::") {
        out.push_str(&rest[..i + 2]);
        rest = rest[i + 2..].trim_start_matches([' ', '\t']);
    }
    out.push_str(rest);
    out
}

fn squeeze_jvm_dots(lang: Lang, mut s: &str) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(s.len());
    let mut starts = vec![0];
    while let Some(at) = s.find(char::is_whitespace) {
        out.push_str(&s[..at]);
        let tail = s[at..].trim_start();
        let gap = &s[at..s.len() - tail.len()];
        let join = ends_with_member_dot(lang, &out)
            || (tail.starts_with('.') && !(lang == Lang::Kotlin && tail.starts_with("..")));
        for (i, _) in gap.match_indices('\n') {
            starts.push(out.len() + if join { 0 } else { i + 1 });
        }
        if !join {
            out.push_str(gap);
        }
        s = tail;
    }
    out.push_str(s);
    (out, starts)
}

pub fn environment_call_reason(lang: Lang, callee: &str) -> Option<String> {
    let call = format!("{callee}(");
    environment(lang).contains(&call.as_str()).then(|| {
        format!("reads the environment (`{callee}`): the recording would hold this machine's value")
    })
}

pub(super) fn python_clock_read(name: &str) -> bool {
    name.contains('.')
        && clock_and_random(Lang::Python)
            .iter()
            .any(|needle| match needle.strip_suffix('(') {
                Some(call) => name == call,
                None => name.starts_with(needle),
            })
}

pub(super) fn python_clock_reason(name: &str) -> Option<String> {
    python_clock_read(name)
        .then(|| format!("takes nothing and reads the clock or randomness (`{name}`): one recorded case is one moment"))
}

pub fn function_reason(lang: Lang, params: &[&str], code: &str) -> Option<String> {
    reason_with(lang, params, code, observes(lang))
}

pub(super) fn is_platform_jvm_path(path: &str) -> bool {
    ["java.", "javax.", "jdk.", "sun.", "com.sun.", "kotlin."]
        .iter()
        .any(|prefix| path.starts_with(prefix))
}

pub fn import_aliases(lang: Lang, source: &str) -> Vec<(String, String)> {
    if !source.contains("import") {
        return Vec::new();
    }
    match lang {
        Lang::Python => {
            let mut names: Vec<_> = super::python::module_import_aliases(source)
                .into_iter()
                .collect();
            names.sort();
            names
        }
        Lang::Java => super::java::static_import_aliases(source),
        Lang::Kotlin => super::kotlin::platform_import_aliases(source),
        _ => Vec::new(),
    }
}

pub(super) fn expand_aliases(
    code: &str,
    params: &[&str],
    aliases: &HashMap<String, String>,
) -> String {
    expand_visible_aliases(code, aliases, |name, _| !params.contains(&name))
}

pub(super) fn expand_visible_aliases(
    code: &str,
    aliases: &HashMap<String, String>,
    visible: impl Fn(&str, usize) -> bool,
) -> String {
    if aliases.is_empty() {
        return code.to_string();
    }
    let mut out = String::with_capacity(code.len());
    let mut last = 0;
    for (i, c) in code.char_indices() {
        if !is_ident(c)
            || code[..i]
                .chars()
                .next_back()
                .is_some_and(|c| is_ident(c) || c == '.')
        {
            continue;
        }
        let tail = &code[i..];
        let end = tail.find(|c| !is_ident(c)).unwrap_or(tail.len());
        let name = &tail[..end];
        if let Some(qualified) = aliases.get(name)
            && visible(name, i)
            && tail[end..]
                .trim_start_matches([' ', '\t'])
                .starts_with(['(', '.', '['])
        {
            out.push_str(&code[last..i]);
            out.push_str(qualified);
            last = i + end;
        }
    }
    out.push_str(&code[last..]);
    out
}

fn expand_imports(lang: Lang, source: &str, code: &str, params: &[&str]) -> String {
    if lang == Lang::Java {
        return super::java::resolve_static_calls(source, code);
    }
    if lang == Lang::Kotlin && source.len() == code.len() && source.contains("import") {
        return super::kotlin::expand_platform_imports(source, code);
    }
    let aliases = import_aliases(lang, source).into_iter().collect();
    expand_aliases(code, params, &aliases)
}

pub fn reason_with_imports(
    lang: Lang,
    params: &[&str],
    code: &str,
    source: &str,
) -> Option<String> {
    let expanded = expand_imports(lang, source, code, params);
    function_reason(lang, params, &expanded)
}

fn reason_with(lang: Lang, params: &[&str], code: &str, observed: bool) -> Option<String> {
    check_effects(lang, params, code, observed, observed, false)
}

pub(super) fn python_text_reason(params: &[&str], code: &str, method: bool) -> Option<String> {
    check_effects(
        Lang::Python,
        params,
        code,
        !method && observes(Lang::Python),
        !method && observes(Lang::Python),
        true,
    )
}

pub(crate) fn constructor_reason(params: &[&str], code: &str) -> Option<String> {
    check_effects(Lang::Ts, params, code, false, true, false)
}

fn check_effects(
    lang: Lang,
    params: &[&str],
    code: &str,
    observed: bool,
    review_stdout: bool,
    defer_python_imports: bool,
) -> Option<String> {
    let raw = code;
    let code = blank(lang, code);
    if lang != Lang::C
        && !observed
        && let Some(why) = mutated_param(lang, params, &code)
    {
        return Some(format!(
            "{why}: the recording only compares return values, not the arguments after the call"
        ));
    }
    let lowered;
    let lower_hay = code.to_ascii_lowercase();
    let squeezed;
    let state_hay = if lang == Lang::Powershell {
        squeezed = squeeze_static_members(&lower_hay);
        &squeezed
    } else if matches!(lang, Lang::Java | Lang::Kotlin | Lang::Ts) {
        squeezed = squeeze_jvm_dots(lang, &code).0;
        &squeezed
    } else {
        &code
    };
    let find = |hay: &str, needles: &[&str]| -> Option<String> {
        needles.iter().find_map(|n| {
            if defer_python_imports && super::python::requires_import(n.trim_end_matches('(')) {
                return None;
            }
            if lang == Lang::Ts
                && ((params.contains(&"process") && n.starts_with("process."))
                    || (params.contains(&"os") && n.starts_with("os.")))
            {
                return None;
            }
            let n = if lang == Lang::Powershell {
                n.to_ascii_lowercase()
            } else {
                n.to_string()
            };
            find_all(lang, hay, &n)
                .next()
                .map(|_| n.trim_end_matches(['(', ' ', '.']).to_string())
        })
    };
    if let Some(what) = find(state_hay, environment(lang)) {
        return Some(format!(
            "reads the environment (`{what}`): the recording would hold this machine's value"
        ));
    }
    if let Some(what) = find(state_hay, shared_state(lang)) {
        return Some(format!(
            "uses state outside its arguments (`{what}`): a port would own a second copy"
        ));
    }
    if params.is_empty()
        && let Some(what) = find(state_hay, clock_and_random(lang)).or_else(|| match lang {
            Lang::Powershell => powershell_time_only(raw, &lower_hay),
            Lang::Csharp => csharp_time_only(raw, &code),
            _ => None,
        })
    {
        return Some(format!(
            "takes nothing and reads the clock or randomness (`{what}`): one recorded case is one moment"
        ));
    }
    let hay = if lang == Lang::Powershell {
        lowered = code.to_ascii_lowercase();
        &lowered
    } else {
        &code
    };
    unobserved_print(lang, hay, review_stdout)
        .map(|p| format!("prints (`{p}`): the recording only compares return values, not output"))
}

fn unobserved_print(lang: Lang, hay: &str, observed: bool) -> Option<&'static str> {
    prints(lang)
        .iter()
        .copied()
        .find(|p| {
            let mut calls = find_all(lang, hay, p);
            if observed && stdout_printers(lang).contains(p) {
                calls.any(|at| writes_elsewhere(lang, call_text(hay, at)))
            } else {
                calls.next().is_some()
            }
        })
        .map(|p| p.trim_end_matches(['(', ' ', '.']))
        .or_else(|| jvm_print_references(lang, hay).find(|p| !observed || *p != "System.out"))
        .or_else(|| php_stream_write(lang, hay))
        .or_else(|| {
            (lang == Lang::C
                && find_all(lang, hay, "write(").any(|at| writes_to_console(call_text(hay, at))))
            .then_some("write")
        })
}

fn php_stream_write(lang: Lang, hay: &str) -> Option<&'static str> {
    if lang != Lang::Php {
        return None;
    }
    ["fwrite", "fputs", "fprintf"].into_iter().find(|name| {
        find_all(lang, hay, &format!("{name}(")).any(|at| {
            let args = call_text(hay, at)
                .strip_prefix(name)
                .and_then(call_args)
                .unwrap_or("")
                .trim_start();
            let stream = args.strip_prefix('\\').unwrap_or(args);
            ["STDOUT", "STDERR"].iter().any(|std| {
                stream
                    .strip_prefix(std)
                    .is_some_and(|tail| tail.trim_start().starts_with([',', ')']))
            })
        })
    })
}

pub(super) fn c_output_name(name: &str) -> bool {
    name == "write"
        || prints(Lang::C)
            .iter()
            .any(|needle| call_name(needle) == name)
}

fn writes_to_console(call: &str) -> bool {
    let fd = call
        .strip_prefix("write")
        .and_then(call_args)
        .and_then(|args| args.split(',').next())
        .map(str::trim);
    fd.is_some_and(is_console_descriptor)
}

pub(super) fn is_console_descriptor(fd: &str) -> bool {
    matches!(fd, "1" | "2" | "STDOUT_FILENO" | "STDERR_FILENO")
}

pub fn scan_risks(lang: Lang, source: &str, facts: &mut crate::ts::scan::FileFacts) {
    use crate::risks::Risk;
    if matches!(lang, Lang::Python | Lang::Ts) {
        return;
    }
    let code = blank(lang, source);
    let code = if lang == Lang::Powershell {
        code.to_ascii_lowercase()
    } else {
        code
    };
    let code = expand_imports(lang, source, &code, &[]);
    let state: &[&str] = if lang == Lang::Ruby {
        &["$"]
    } else {
        shared_state(lang)
    };
    let lists: [(&[&str], Risk); 3] = [
        (environment(lang), Risk::SharedState),
        (state, Risk::SharedState),
        (clock_and_random(lang), Risk::ClockAndRandom),
    ];
    if matches!(lang, Lang::Java | Lang::Kotlin) {
        let (code, starts) = squeeze_jvm_dots(lang, &code);
        for (needles, risk) in lists {
            for needle in needles {
                let class = if needle.starts_with("java.") || needle.starts_with("kotlin.") {
                    needle.find(char::is_uppercase).unwrap_or(0)
                } else {
                    0
                };
                for at in find_all(lang, &code, needle) {
                    let line = starts.partition_point(|&start| start <= at + class);
                    facts
                        .risks
                        .entry(risk)
                        .or_default()
                        .push(u32::try_from(line).unwrap_or(u32::MAX));
                }
            }
            if let Some(lines) = facts.risks.get_mut(&risk) {
                lines.sort_unstable();
                lines.dedup();
            }
        }
        return;
    }
    let raw_lines: Vec<&str> = source.lines().collect();
    let squeezed;
    let mut powershell_tail = if lang == Lang::Powershell {
        squeezed = squeeze_static_members(&code);
        squeezed.as_str()
    } else {
        ""
    };
    let powershell_time_only_lines: Vec<usize> = if lang == Lang::Powershell {
        powershell_time_only_at(source, &code)
            .into_iter()
            .map(|(at, _)| code[..at].matches('\n').count())
            .collect()
    } else {
        Vec::new()
    };
    for (n, line) in code.lines().enumerate() {
        let line_no = u32::try_from(n + 1).unwrap_or(u32::MAX);
        let (hay, prefix_len) = if lang == Lang::Powershell {
            let tail = powershell_tail;
            let (head, remaining) = tail.split_once('\n').unwrap_or((tail, ""));
            powershell_tail = remaining;
            (tail, head.trim_end_matches('\r').len())
        } else {
            (line, line.len())
        };
        let time_only = match lang {
            Lang::Powershell => powershell_time_only_lines.contains(&n),
            Lang::Csharp => {
                csharp_time_only(raw_lines.get(n).copied().unwrap_or(""), line).is_some()
            }
            _ => false,
        };
        for (needles, risk) in &lists {
            let hit = needles.iter().any(|needle| {
                let needle = if lang == Lang::Powershell {
                    needle.to_ascii_lowercase()
                } else {
                    (*needle).to_string()
                };
                find_all_in_prefix(lang, hay, &needle, prefix_len, true)
                    .next()
                    .is_some()
            }) || (*risk == Risk::ClockAndRandom && time_only);
            if hit {
                let lines = facts.risks.entry(*risk).or_default();
                if !lines.contains(&line_no) {
                    lines.push(line_no);
                }
            }
        }
    }
}

pub const LOGS_THROUGH_LOGGING: &str = "logs through `logging`: the port's log lines won't reach \
     Python's logging handlers unless you forward them";

pub const PYTHON_WARNS: &str = "calls `warnings.warn`: the port issues no warning, and a project \
     running with `-W error` (or a warnings filter set to \"error\") turns this warning into an \
     exception, so behavior can differ";

pub const NODE_EMITS_WARNING: &str = "calls `process.emitWarning`: the port emits no warning, so \
     `process.on('warning')` listeners never see it, and under `--throw-deprecation` a \
     `DeprecationWarning` is thrown as an uncaught exception, so behavior can differ";

pub(super) const PYTHON_LOG_METHODS: &[&str] = &[
    "debug",
    "info",
    "warning",
    "warn",
    "error",
    "exception",
    "critical",
    "fatal",
    "log",
];

pub fn port_warnings(
    lang: Lang,
    code: &str,
    loggers: &[String],
    aliases: &HashMap<String, String>,
) -> Vec<String> {
    let code = blank(lang, code);
    let calls = |needle: &str| find_all(lang, &code, needle).next().is_some();
    let mut out = Vec::new();
    match lang {
        Lang::Python => {
            let warns = names_of(aliases, "warnings", &["warn", "warn_explicit"]);
            if warns.iter().any(|n| calls(n)) {
                out.push(PYTHON_WARNS.to_string());
            }
            if python_logs(&code, loggers, aliases) {
                out.push(LOGS_THROUGH_LOGGING.to_string());
            }
        }
        Lang::Ts
            if names_of(aliases, "process", &["emitWarning"])
                .iter()
                .any(|n| calls(n)) =>
        {
            out.push(NODE_EMITS_WARNING.to_string());
        }
        _ => {}
    }
    out
}

fn names_of(aliases: &HashMap<String, String>, module: &str, members: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for (local, full) in std::iter::once((module, module)).chain(
        aliases
            .iter()
            .map(|(local, full)| (local.as_str(), full.as_str())),
    ) {
        if full == module {
            out.extend(members.iter().map(|m| format!("{local}.{m}(")));
        } else if let Some(member) = full
            .strip_prefix(module)
            .and_then(|rest| rest.strip_prefix('.'))
            && members.contains(&member)
        {
            out.push(format!("{local}("));
        }
    }
    out
}

fn python_logs(code: &str, loggers: &[String], aliases: &HashMap<String, String>) -> bool {
    let lang = Lang::Python;
    let method_call = |rest: &str| {
        rest.strip_prefix('.').is_some_and(|rest| {
            PYTHON_LOG_METHODS
                .iter()
                .any(|m| rest.strip_prefix(m).and_then(call_args).is_some())
        })
    };
    let chained = get_logger_calls(aliases).iter().any(|needle| {
        find_all(lang, code, needle).any(|at| {
            let call = call_text(code, at);
            method_call(code[at + call.len()..].trim_start_matches([' ', '\t']))
        })
    });
    let mut names: Vec<String> = loggers.to_vec();
    names.extend(python_logger_names(code, aliases));
    chained
        || names_of(aliases, "logging", PYTHON_LOG_METHODS)
            .iter()
            .any(|needle| find_all(lang, code, needle).next().is_some())
        || names.iter().any(|name| {
            PYTHON_LOG_METHODS.iter().any(|m| {
                find_all(lang, code, &format!("{name}.{m}("))
                    .next()
                    .is_some()
            })
        })
}

fn get_logger_calls(aliases: &HashMap<String, String>) -> Vec<String> {
    let mut out = names_of(aliases, "logging", &["getLogger"]);
    out.push("getLogger(".to_string());
    out
}

pub fn python_logger_names(code: &str, aliases: &HashMap<String, String>) -> Vec<String> {
    let code = blank(Lang::Python, code);
    let mut names = Vec::new();
    for needle in get_logger_calls(aliases) {
        for at in find_all(Lang::Python, &code, &needle) {
            let before = code[..at].trim_end_matches([' ', '\t']);
            let Some(target) = before.strip_suffix('=') else {
                continue;
            };
            if target.ends_with(['=', '!', '<', '>', ':']) {
                continue;
            }
            let statement = &target[target.rfind(['\n', ';']).map_or(0, |i| i + 1)..];
            let name = statement
                .split_once(':')
                .map_or(statement, |(name, _)| name)
                .trim();
            if !name.is_empty()
                && name.chars().all(is_ident)
                && !name.starts_with(|c: char| c.is_ascii_digit())
                && !names.iter().any(|n| n == name)
            {
                names.push(name.to_string());
            }
        }
    }
    names
}

pub fn called_param(lang: Lang, untyped: &[&str], code: &str) -> Option<String> {
    let code = blank(lang, code);
    const HANDED_TO: &[&str] = &[
        ".map(",
        ".forEach(",
        ".filter(",
        ".reduce(",
        ".some(",
        ".every(",
        ".find(",
        ".findIndex(",
        ".flatMap(",
        ".sort(",
        ".then(",
        ".catch(",
        ".replace(",
        ".replaceAll(",
    ];
    untyped.iter().find_map(|name| {
        let handed = HANDED_TO.iter().any(|m| {
            code.match_indices(m).any(|(i, _)| {
                let arg = &code[i + m.len()..];
                arg.trim_start().starts_with(name)
                    && !arg.trim_start()[name.len()..].starts_with(is_ident)
            })
        });
        if handed {
            return Some(format!(
                "hands its parameter `{name}` to a method that calls it: a function value cannot cross the bridge"
            ));
        }
        let at = find_all(lang, &code, name).find(|&at| {
            let after = &code[at + name.len()..];
            call_args(after).is_some() && !after.chars().next().is_some_and(is_ident)
        })?;
        let line_start = code[..at].rfind('\n').map_or(0, |n| n + 1);
        let head = code[line_start..at].trim_end();
        (!head.ends_with("function") && !head.ends_with("function*")).then(|| {
            format!("calls its parameter `{name}`: a function value cannot cross the bridge")
        })
    })
}

pub fn has_value_return(lang: Lang, body: &str) -> bool {
    let code = blank(lang, body);
    code.match_indices("return").any(|(i, _)| {
        let before = code[..i].chars().next_back();
        if before.is_some_and(is_ident) {
            return false;
        }
        let after = &code[i + "return".len()..];
        if after.chars().next().is_some_and(is_ident) {
            return false;
        }
        let rest = after.trim_start_matches([' ', '\t']);
        !(rest.is_empty() || rest.starts_with([';', '\n', '\r', '}']))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powershell_doubled_quotes_do_not_swallow_following_code() {
        assert!(reason(Lang::Powershell, &[], "$q = ''''\nGet-Date").is_some());
        assert!(reason(Lang::Powershell, &[], "$q = \"\"\"\"\nGet-Date").is_some());
        assert_eq!(reason(Lang::Powershell, &[], "$s = 'it''s Get-Date'"), None);
    }

    #[test]
    fn escaped_double_brace_in_formatted_string_stays_blanked() {
        assert_eq!(
            reason(
                Lang::Python,
                &[],
                "def f():\n    return f\"{{os.environ['HOME']}}\""
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Csharp,
                &[],
                "string F() => $\"{{Environment.GetEnvironmentVariable(\\\"HOME\\\")}}\";"
            ),
            None
        );
        assert!(
            reason(
                Lang::Python,
                &[],
                "def f():\n    return f\"{{{os.environ['HOME']}}}\""
            )
            .is_some()
        );
    }

    #[test]
    fn code_inside_an_interpolation_stays_visible_and_the_text_around_it_does_not() {
        for (lang, code) in [
            (
                Lang::Kotlin,
                "fun home(x: Int): String = \"${System.getenv(\"HOME\")}:$x\"",
            ),
            (Lang::Ts, "const f = (x) => `${process.env.HOME}/${x}`"),
            (
                Lang::Ruby,
                "def home(x)\n  \"#{ENV.fetch('HOME')}/#{x}\"\nend",
            ),
            (
                Lang::Python,
                "def home(x):\n    return f\"{os.environ['HOME']}/{x}\"",
            ),
            (
                Lang::Csharp,
                "string Home(int x) => $\"{Environment.GetEnvironmentVariable(\"HOME\")}/{x}\";",
            ),
            (
                Lang::Php,
                "function home($x) { return \"{$_SERVER['HOME']}/$x\"; }",
            ),
            (
                Lang::Php,
                "function home2($x) { return \"${a[getenv('HOME')]}/$x\"; }",
            ),
            (
                Lang::Swift,
                "func home(_ x: Int) -> String { \"\\(ProcessInfo.processInfo.environment[\"HOME\"]!)/\\(x)\" }",
            ),
            (
                Lang::Powershell,
                "function Home($x) { \"$($env:HOME)/$x\" }",
            ),
        ] {
            let blanked = blank(lang, code);
            let env = environment(lang).iter().any(|e| blanked.contains(e));
            assert!(
                env,
                "{lang:?}: the environment read was blanked: {blanked:?}"
            );
        }
        let plain = blank(
            Lang::Python,
            "x = \"os.environ {os.environ}\"\nf = f\"os.environ {1}\"",
        );
        assert!(!plain.contains("os.environ"), "{plain:?}");
        for (lang, code) in [
            (
                Lang::Ts,
                "const f = (x) => `${ /* } */ process.env.HOME }/${x}`",
            ),
            (
                Lang::Kotlin,
                "fun f(x: Int) = \"${ /* } */ System.getenv(\"HOME\") }:$x\"",
            ),
            (
                Lang::Ts,
                "const f = (x) => `${ // }\n process.env.HOME }/${x}`",
            ),
            (
                Lang::Kotlin,
                "fun f(x: Int) = \"${ /* a /* b */ } */ System.getenv(\"HOME\") }:$x\"",
            ),
            (
                Lang::Swift,
                "func f(_ x: Int) -> String { \"\\( /* a /* b */ ) */ ProcessInfo.processInfo.environment[\"HOME\"]! )/\\(x)\" }",
            ),
        ] {
            let blanked = blank(lang, code);
            let env = environment(lang).iter().any(|e| blanked.contains(e));
            assert!(
                env,
                "{lang:?}: a comment closed the interpolation: {blanked:?}"
            );
        }
        let open = blank(
            Lang::Kotlin,
            "val s = \"${System.getenv(\"HOME\"\nval t = 1",
        );
        assert!(open.contains("val t = 1"), "{open:?}");
    }

    #[test]
    fn only_languages_with_a_post_call_test_are_observed() {
        for lang in [
            Lang::Ts,
            Lang::Python,
            Lang::Ruby,
            Lang::Go,
            Lang::Java,
            Lang::Kotlin,
            Lang::Php,
            Lang::Csharp,
        ] {
            assert!(observes(lang), "{lang:?}");
        }
        for lang in [Lang::Powershell, Lang::Swift, Lang::C] {
            assert!(
                !observes(lang),
                "{lang:?} has no test that plants a no-op port yet"
            );
            assert_eq!(
                observed(lang, &["xs"], "xs.sort(); print(xs)"),
                Observed::default()
            );
        }
    }

    #[test]
    fn a_top_level_function_of_an_observed_language_is_kept_only_for_what_is_not_seen() {
        let seen = observed(
            Lang::Python,
            &["xs", "s"],
            "def f(xs, s):\n    xs.append(1)\n    print(s)\n    return s",
        );
        assert_eq!(seen.mutates, ["xs"]);
        assert!(seen.prints);
        assert_eq!(
            function_reason(
                Lang::Python,
                &["xs"],
                "def f(xs):\n    xs.append(1)\n    print(xs)\n    return 1"
            ),
            None
        );
        for code in [
            "def f(s):\n    print(s, file=sys.stderr)\n    return s",
            "def f(s):\n    print (s, file=sys.stderr)\n    return s",
            "def f(s):\n    sys.stderr.write(s)\n    return s",
        ] {
            assert!(
                function_reason(Lang::Python, &["s"], code).is_some_and(|r| r.contains("prints")),
                "{code}"
            );
        }
        assert!(
            function_reason(
                Lang::Ts,
                &["s"],
                "function f(s) { console.error(s); return s }"
            )
            .is_some_and(|r| r.contains("prints"))
        );
        assert!(
            reason(
                Lang::Python,
                &["xs"],
                "def f(self, xs):\n    xs.append(1)\n    return 1"
            )
            .is_some()
        );
        assert!(
            function_reason(Lang::Ts, &[], "function f() { return process.env.HOME }").is_some()
        );
    }

    #[test]
    fn void_returns_are_nothing() {
        for r in ["void", "undefined", "Promise<void>", " null "] {
            assert!(returns_nothing(r), "{r}");
        }
        for r in ["number", "unknown", "string | undefined", "void[]"] {
            assert!(!returns_nothing(r), "{r}");
        }
    }

    #[test]
    fn mutation_spellings() {
        let cases: &[(Lang, &str, &str)] = &[
            (Lang::Ts, "a", "function f(a){ a.push(1); return 1 }"),
            (Lang::Ts, "o", "function f(o){ o.n = 99; return 1 }"),
            (Lang::Ts, "o", "function f(o){ o.a.b += 1; return 1 }"),
            (Lang::Ts, "a", "function f(a){ a[0] = 1; return 1 }"),
            (Lang::Ts, "d", "function f(d){ d.setHours(1); return 1 }"),
            (
                Lang::Python,
                "xs",
                "def f(xs):\n    xs.sort()\n    return 1",
            ),
            (
                Lang::Python,
                "xs",
                "def f(xs):\n    xs[0] += 1\n    return 1",
            ),
            (Lang::Python, "d", "def f(d):\n    del d['k']\n    return 1"),
            (
                Lang::Java,
                "xs",
                "int f(List<Integer> xs){ Collections.sort(xs); return 1; }",
            ),
            (
                Lang::Go,
                "xs",
                "func F(xs []int) int { sort.Ints(xs); return 1 }",
            ),
            (Lang::Ruby, "s", "def f(s)\n  s << \"!\"\n  1\nend"),
            (Lang::Ruby, "xs", "def f(xs)\n  xs.sort!\n  1\nend"),
            (
                Lang::Powershell,
                "List",
                "function F { param($List) $list.Add(1); 1 }",
            ),
            (Lang::Php, "o", "function f($o) { $o->x = 1; return 1; }"),
        ];
        for (lang, param, code) in cases {
            let why = reason(*lang, &[param], code);
            assert!(
                why.as_deref().is_some_and(|w| w.contains("mutates")),
                "{lang:?} {code}: {why:?}"
            );
        }
    }

    #[test]
    fn kotlin_java_util_array_and_collection_helpers_mutate_parameters() {
        for code in [
            "fun f(xs: IntArray): Int { Arrays.sort(xs); return 1 }",
            "fun f(xs: IntArray): Int { java.util.Arrays.sort(xs); return 1 }",
            "fun f(xs: IntArray): Int { Arrays.fill(xs, 0); return 1 }",
            "fun f(xs: IntArray): Int { Arrays.setAll(xs) { it }; return 1 }",
            "fun f(xs: IntArray): Int { Arrays.parallelSort(xs); return 1 }",
            "fun f(xs: IntArray): Int { Arrays.parallelSetAll(xs) { it }; return 1 }",
            "fun f(xs: IntArray): Int { Arrays.parallelPrefix(xs) { a, b -> a + b }; return 1 }",
            "fun f(xs: MutableList<Int>): Int { Collections.swap(xs, 0, 1); return 1 }",
            "fun f(xs: MutableList<Int>): Int { Collections.fill(xs, 0); return 1 }",
            "fun f(xs: MutableList<Int>): Int { Collections.rotate(xs, 1); return 1 }",
        ] {
            let why = reason(Lang::Kotlin, &["xs"], code);
            assert!(
                why.as_deref().is_some_and(|w| w.contains("mutates")),
                "{code}: {why:?}"
            );
        }
        let code = "fun f(xs: IntArray): Int { com.acme.Arrays.sort(xs); return 1 }";
        assert_eq!(reason(Lang::Kotlin, &["xs"], code), None, "{code}");
    }

    #[test]
    fn java_parallel_array_helpers_and_rotate_mutate_parameters() {
        for code in [
            "int f(int[] xs) { Arrays.parallelSort(xs); return 1; }",
            "int f(int[] xs) { Arrays.parallelSetAll(xs, i -> i); return 1; }",
            "int f(int[] xs) { Arrays.parallelPrefix(xs, Integer::sum); return 1; }",
            "int f(List<Integer> xs) { Collections.rotate(xs, 1); return 1; }",
        ] {
            let why = reason(Lang::Java, &["xs"], code);
            assert!(
                why.as_deref().is_some_and(|w| w.contains("mutates")),
                "{code}: {why:?}"
            );
        }
    }

    #[test]
    fn jvm_helpers_only_mutate_a_complete_parameter_argument() {
        for lang in [Lang::Java, Lang::Kotlin] {
            for (arg, changed) in [
                ("(( xs ))", true),
                ("(xs), 0, 1", true),
                ("xs.clone()", false),
                ("(xs).clone()", false),
                ("xs[0]", false),
                ("(xs[0])", false),
                ("xs + ys", false),
            ] {
                let code = format!("Arrays.parallelSort({arg})");
                assert_eq!(
                    mutated_param(lang, &["xs"], &code).is_some(),
                    changed,
                    "{lang:?}: {code}"
                );
            }
        }
    }

    #[test]
    fn jvm_wrappers_preserve_identity_and_java_dollars_are_part_of_the_name() {
        for (lang, arg, changes) in [
            (Lang::Java, "(int[]) xs", true),
            (Lang::Java, "((java.lang.String []) (xs))", true),
            (Lang::Java, "(int[]) xs.clone()", false),
            (Lang::Java, "xs[0]", false),
            (Lang::Kotlin, "xs!!", true),
            (Lang::Kotlin, "(xs!!)!!", true),
            (Lang::Kotlin, "xs!!.clone()", false),
        ] {
            let code = format!("java.util.Arrays.parallelSort({arg})");
            assert_eq!(
                mutated_param(lang, &["xs"], &code).is_some(),
                changes,
                "{code}"
            );
        }
        for call in ["java.util.Arrays.parallelSort(xs)", "xs[0] = 1"] {
            assert!(
                mutated_param(Lang::Java, &["$xs"], call).is_none(),
                "{call}"
            );
        }
        assert_eq!(
            observed(
                Lang::Java,
                &["xs", "$xs"],
                "java.util.Arrays.parallelSort($xs)"
            )
            .mutates,
            ["$xs"]
        );
    }

    #[test]
    fn fully_qualified_java_arrays_mutate_parameters() {
        let code = "int f(int[] xs) { java.util.Arrays.sort(xs); return 1; }";
        let why = reason(Lang::Java, &["xs"], code);
        assert!(
            why.as_deref().is_some_and(|w| w.contains("mutates")),
            "{code}: {why:?}"
        );

        let code = "int f(int[] xs) { com.acme.Arrays.sort(xs); return 1; }";
        assert_eq!(reason(Lang::Java, &["xs"], code), None, "{code}");
    }

    #[test]
    fn pure_code_has_no_effect() {
        let cases: &[(Lang, &str, &str)] = &[
            (
                Lang::Ts,
                "a",
                "function f(a){ const b = [...a]; b.sort(); return b }",
            ),
            (
                Lang::Ts,
                "a",
                "function f(a){ a = a.slice(); return a.length == 1 }",
            ),
            (
                Lang::Ts,
                "s",
                "function f(s){ return s.replace('a', 'b') } // console.log(s)",
            ),
            (
                Lang::Python,
                "xs",
                "def f(xs):\n    \"\"\"print(xs)\"\"\"\n    return sorted(xs)",
            ),
            (
                Lang::Python,
                "xs",
                "def f(xs):\n    ys = list(xs)\n    ys.append(1)\n    return ys",
            ),
            (Lang::Java, "x", "int f(int x){ int y = x << 2; return y; }"),
        ];
        for (lang, param, code) in cases {
            assert_eq!(reason(*lang, &[param], code), None, "{lang:?} {code}");
        }
    }

    #[test]
    fn swift_file_handle_writes_are_prints() {
        assert!(
            reason(
                Lang::Swift,
                &[],
                "func f() -> Int { FileHandle.standardOutput.write(Data()); return 2 }",
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::Swift,
                &[],
                "func f() -> Int { FileHandle.standardError.write(Data()); return 2 }",
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::Swift,
                &[],
                "func f() -> Int { _ = FileHandle.standardOutputEnabled; return 2 }",
            )
            .is_none()
        );
        assert!(
            reason(
                Lang::Swift,
                &[],
                "func f() -> Int { _ = FileHandle.standardInput; return 2 }",
            )
            .is_none()
        );
        assert!(
            reason(
                Lang::Swift,
                &[],
                "func f() -> Int { System.FileHandle.standardOutput.write(Data()); return 2 }",
            )
            .is_none()
        );
    }

    #[test]
    fn jvm_print_method_references_distinguish_stdout_from_stderr() {
        for lang in [Lang::Java, Lang::Kotlin] {
            for (body, stdout, stderr) in [
                ("xs.forEach(System.err::println)", false, true),
                ("es.forEach(Throwable::printStackTrace)", false, true),
                ("xs.forEach(System.out::println)", true, false),
                ("xs.forEach(System.out /* stream */ :: print)", true, false),
                ("xs.forEach(System.err::checkError)", false, false),
                ("xs.forEach(MySystem.out::println)", false, false),
                ("xs.forEach(com.acme.System.out::println)", false, false),
                ("xs.forEach(java.lang.System.err::println)", false, true),
                (
                    "Consumer<PrintWriter> render = e::printStackTrace;",
                    false,
                    false,
                ),
                ("xs.map(::printStackTrace)", false, false),
                ("register(sink::write)", false, false),
                ("xs.forEach(Throwable::printStackTraceLater)", false, false),
                (r#"return "System.err::println""#, false, false),
            ] {
                assert_eq!(
                    reason(lang, &[], body).is_some(),
                    stdout || stderr,
                    "{body}"
                );
                assert_eq!(function_reason(lang, &[], body).is_some(), stderr, "{body}");
                assert_eq!(observed(lang, &[], body).prints, stdout, "{body}");
            }
        }
    }

    #[test]
    fn prints_are_found_but_not_look_alikes() {
        assert!(reason(Lang::Ts, &[], "function f(){ console.log(1); return 2 }").is_some());
        for call in [
            "console.dir(x)",
            "console.dirxml(x)",
            "console.count('n')",
            "console.group('g')",
            "console.groupCollapsed('g')",
            "console.timeEnd('t')",
            "console.timeLog('t')",
            "console.trace()",
            "console.assert(false, 'x')",
        ] {
            let code = format!("function f(x){{ {call}; return 2 }}");
            assert!(reason(Lang::Ts, &[], &code).is_some(), "{code}");
        }
        for code in [
            "function f(x){ x.dir(1); return 2 }",
            "function f(x){ counter.count('n'); return 2 }",
            "function f(x){ myconsole.trace(); return 2 }",
            "function f(x){ this.console.dir(1); return 2 }",
        ] {
            assert!(reason(Lang::Ts, &[], code).is_none(), "{code}");
        }
        for (call, seen) in [
            ("console.dir(x)", true),
            ("console.count('n')", false),
            ("console.group('g')", false),
            ("console.groupCollapsed('g')", false),
            ("console.trace()", false),
            ("console.assert(false)", false),
            ("console.timeEnd('t')", false),
        ] {
            let code = format!("function f(x){{ {call}; return 2 }}");
            assert_eq!(observed(Lang::Ts, &[], &code).prints, seen, "{code}");
        }
        assert!(reason(Lang::Python, &[], "def f():\n    print(1)\n    return 2").is_some());
        assert!(reason(Lang::Python, &[], "def f():\n    pprint(1)\n    return 2").is_none());
        assert!(
            reason(
                Lang::Java,
                &[],
                "int f(){ System.out.println(1); return 2; }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::Java,
                &[],
                "int f(String s){ try { return Integer.parseInt(s); } catch (Exception e) { e.printStackTrace(); return 0; } }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::Kotlin,
                &[],
                "fun f(s: String): Int { try { return s.toInt() } catch (e: Exception) { e.printStackTrace(); return 0 } }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::Java,
                &[],
                "String f(Exception e){ StringWriter sw = new StringWriter(); e.printStackTrace(new PrintWriter(sw)); return sw.toString(); }"
            )
            .is_none()
        );
        assert!(reason(Lang::Go, &[], "func F() int { fmt.Println(1); return 2 }").is_some());
        for code in [
            "func F() int { print(1); return 2 }",
            "func F() int { slog.Info(\"x\"); return 2 }",
            "func F(ctx context.Context) int { slog.InfoContext(ctx, \"x\"); return 2 }",
            "func F(ctx context.Context) int { slog.WarnContext(ctx, \"x\"); return 2 }",
            "func F(ctx context.Context) int { slog.ErrorContext(ctx, \"x\"); return 2 }",
            "func F(ctx context.Context) int { slog.DebugContext(ctx, \"x\"); return 2 }",
            "func F(ctx context.Context) int { slog.LogAttrs(ctx, slog.LevelInfo, \"x\"); return 2 }",
        ] {
            assert!(reason(Lang::Go, &[], code).is_some(), "{code}");
        }
        assert_eq!(
            find_all(Lang::Go, "fmt.Print(1); x.print(1); print(1)", "print(").count(),
            1
        );
        assert!(reason(Lang::Go, &[], "func F() int { x.print(1); return 2 }").is_none());
        assert!(reason(Lang::Ruby, &[], "def f\n  puts 1\n  2\nend").is_some());
        for code in [
            "def f\n  printf(\"%d\", 1)\n  2\nend",
            "def f\n  printf \"%d\", 1\n  2\nend",
            "def f\n  putc \"*\"\n  2\nend",
            "def f\n  putc(42)\n  2\nend",
            "def f\n  p 1\n  2\nend",
            "def f(x)\n  p(x)\n  2\nend",
            "def f(x)\n  p x, 1\n  2\nend",
            "def f\n  p :done\n  2\nend",
        ] {
            assert!(reason(Lang::Ruby, &[], code).is_some(), "{code}");
            assert!(observed(Lang::Ruby, &[], code).prints, "{code}");
        }
        for code in [
            "def f\n  p = 1\n  p + 2\nend",
            "def f(p)\n  p.name\nend",
            "def f(p, q)\n  p == q\nend",
            "def f(ps)\n  for p in ps\n    return p\n  end\nend",
            "def f(ps)\n  ps.map { |p| p * 2 }\nend",
            "def f(x)\n  x.printf(1)\nend",
            "def f(x)\n  x.p 1\nend",
            "def f(x)\n  go(p: x)\nend",
            "def p(x)\n  x + 1\nend",
            "def f(p)\n  return p if p\nend",
        ] {
            assert!(reason(Lang::Ruby, &[], code).is_none(), "{code}");
            assert!(!observed(Lang::Ruby, &[], code).prints, "{code}");
        }
        assert!(reason(Lang::Php, &[], "function f() { echo 1; return 2; }").is_some());
        for code in [
            "function f($a) { vprintf('%d', [$a]); return 2; }",
            "function f($a) { fwrite(STDOUT, 'x'); return 2; }",
            "function f($a) { fwrite( STDOUT , 'x'); return 2; }",
            "function f($a) { fwrite (\\STDOUT, 'x'); return 2; }",
            "function f($a) { fputs(STDERR, 'x'); return 2; }",
            "function f($a) { fprintf(STDOUT, '%s', $a); return 2; }",
        ] {
            assert!(reason(Lang::Php, &[], code).is_some(), "{code}");
        }
        for code in [
            "function f($fh) { fwrite($fh, 'x'); return 2; }",
            "function f($fh) { fprintf($fh, '%s', STDOUT); return 2; }",
            "function f($fh) { fputs(STDOUT_LOG, 'x'); return 2; }",
            "function f($fh) { $o->fwrite(STDOUT, 'x'); return 2; }",
        ] {
            assert!(reason(Lang::Php, &[], code).is_none(), "{code}");
        }
        assert!(observed(Lang::Php, &[], "function f() { vprintf('x', []); }").prints);
        assert!(!observed(Lang::Php, &[], "function f() { fwrite(STDOUT, 'x'); }").prints);
        assert!(reason(Lang::Powershell, &[], "function F { Write-Host 1; 2 }").is_some());
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function Write-HostFile { param($Path) $Path }"
            ),
            None
        );
        assert!(
            reason(
                Lang::Csharp,
                &[],
                "int F() { Console.Out.WriteLine(1); return 2; }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::C,
                &[],
                "int f(int d) { putc('0' + d, stdout); return d; }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::C,
                &[],
                "int f(int d) { fputc('*', stdout); return d; }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::C,
                &[],
                "int f(int d) { dprintf(2, \"%d\\n\", d); return d; }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::C,
                &[],
                "int f(struct ops *ops, int c) { ops->putc(c); return c; }"
            )
            .is_none()
        );
        for code in [
            "int f(int d) { write(STDOUT_FILENO, \"x\", 1); return d; }",
            "int f(int d) { write(2, \"x\", 1); return d; }",
            "int f(int d) { wprintf(L\"x\"); return d; }",
            "int f(int d) { putwchar(L'*'); return d; }",
            "int f(int d) { fputws(L\"x\", stderr); return d; }",
        ] {
            assert!(reason(Lang::C, &[], code).is_some(), "{code}");
        }
        for code in [
            "int f(int fd, int n) { write(fd, \"x\", n); return n; }",
            "int f(struct ops *ops, int c) { ops->write(1, \"x\", 1); return c; }",
            "int f(struct s s, int c) { s.write(1, \"x\", 1); return c; }",
        ] {
            assert!(reason(Lang::C, &[], code).is_none(), "{code}");
        }
    }

    #[test]
    fn powershell_prints_through_a_type_literal_named_in_full() {
        for code in [
            "function F { [Console]::WriteLine(1); 2 }",
            "function F { [System.Console]::WriteLine(1); 2 }",
            "function F { [SYSTEM.CONSOLE]::WriteLine(1); 2 }",
        ] {
            let why = reason(Lang::Powershell, &[], code)
                .unwrap_or_else(|| panic!("`[console]::` prints: {code}"));
            assert!(why.contains("prints"), "{code}: {why}");
        }
        for code in [
            "function F { [System.ConsoleColor]::Red; 2 }",
            "function F { \"[System.Console]::WriteLine(1)\" ; 2 }",
            "function F { $System = @{}; $System.Console; 2 }",
            "function F { $a = @(1); $a[$System.Index]; 2 }",
        ] {
            assert!(reason(Lang::Powershell, &[], code).is_none(), "{code}");
        }
        assert!(
            reason(
                Lang::Powershell,
                &[],
                "function F { [Console]::ReadLine(); 2 }"
            )
            .is_some(),
            "`[console]::` errs toward keeping the function in PowerShell"
        );
        assert!(
            reason(
                Lang::Csharp,
                &[],
                "int F() { System.Console.Out.WriteLine(1); return 2; }"
            )
            .is_some()
        );
        assert!(
            reason(Lang::Powershell, &[], "function F { Write-Host 1; 2 }").is_some(),
            "the short cmdlets keep working"
        );
    }

    #[test]
    fn csharp_observes_the_console_writer_but_not_the_raw_stdout_stream() {
        for captured in [
            "int F() { Console.Out.Write(1); return 2; }",
            "int F() { global::System.Console.Out.WriteLine(1); return 2; }",
        ] {
            assert!(observed(Lang::Csharp, &[], captured).prints);
            assert!(function_reason(Lang::Csharp, &[], captured).is_none());
        }

        let raw = "int F() { Console.OpenStandardOutput().WriteByte(65); return 2; }";
        assert!(!observed(Lang::Csharp, &[], raw).prints);
        assert!(function_reason(Lang::Csharp, &[], raw).is_some());
    }

    #[test]
    fn swift_posix_environment_calls_can_be_module_qualified() {
        for call in [
            "getpid()",
            "getppid()",
            "getuid()",
            "geteuid()",
            "gethostname(&buf, 256)",
        ] {
            for module in ["Darwin", "Glibc"] {
                let code = format!("{module}.{call}");
                let why = reason(Lang::Swift, &[], &code);
                assert!(
                    why.is_some_and(|w| w.contains("reads the environment")),
                    "{code}"
                );
            }
            let method = format!("obj.{call}");
            assert_eq!(reason(Lang::Swift, &[], &method), None, "{method}");
        }
    }

    #[test]
    fn environment_clock_and_state_are_found() {
        for code in [
            "public func f(_ x: Int) -> Int {\n    return Calendar.currentCentury + x\n}",
            "public func f(_ x: Int) -> String {\n    return Locale.currentTag + String(x)\n}",
        ] {
            assert_eq!(reason(Lang::Swift, &[], code), None, "{code}");
        }
        for code in [
            "def f(x):\n    return sys.argv_bytes + x",
            "def f(x):\n    return sys.orig_argvs + x",
            "def f(x):\n    return parser.sys.argv[0] + x",
            "def f(x):\n    return parser. sys.argv[0] + x",
            "def f(x):\n    return sys.executable_path + x",
            "def f(x):\n    return time.timezone_name + x",
            "def f(x):\n    return time.tznames[0] + x",
            "def f(x):\n    return x.astimezone(datetime.timezone.utc)",
            "def f(x):\n    return self.shutil.which(x)",
            "def f(x):\n    return os.times_table(x)",
            "def f(x):\n    return platform.systems(x)",
            "def f(x):\n    return platform.machine_name(x)",
            "def f(x):\n    return config.Path.home() + x",
        ] {
            assert_eq!(reason(Lang::Python, &[], code), None, "{code}");
        }
        assert_eq!(
            reason(Lang::Ruby, &[], "def self.f(x)\n  ARGV_LIMIT + x\nend"),
            None
        );

        let env: &[(Lang, &str)] = &[
            (
                Lang::Python,
                "def f(x):\n    return os.environ.get('HOME', '') + x",
            ),
            (
                Lang::Python,
                "def f(x):\n    return os.path.expanduser('~/' + x)",
            ),
            (Lang::Python, "def f(x):\n    return str(os.getpid()) + x"),
            (
                Lang::Python,
                "def f(x):\n    return os.path.join(tempfile.gettempdir(), x)",
            ),
            (
                Lang::Python,
                "def f(x):\n    return getpass.getuser() + ':' + x",
            ),
            (Lang::Python, "def f(x):\n    return os.path.abspath(x)"),
            (Lang::Python, "def f(x):\n    return os.getlogin() + x"),
            (Lang::Python, "def f(x):\n    return platform.node() + x"),
            (
                Lang::Python,
                "def f(x):\n    return os.uname().nodename + x",
            ),
            (Lang::Python, "def f(x):\n    return sys.argv[0] + x"),
            (Lang::Python, "def f(x):\n    return len(sys.orig_argv) + x"),
            (Lang::Python, "def f(x):\n    return sys.executable + x"),
            (
                Lang::Python,
                "def f(x):\n    return platform.uname().node + x",
            ),
            (Lang::Python, "def f(x):\n    return os.cpu_count() * x"),
            (
                Lang::Python,
                "def f(x):\n    return locale.getlocale()[0] + x",
            ),
            (
                Lang::Python,
                "def f(x):\n    return locale.getpreferredencoding() + x",
            ),
            (Lang::Python, "def f(x):\n    return time.tzname[0] + x"),
            (Lang::Python, "def f(x):\n    return x - time.timezone"),
            (
                Lang::Python,
                "def f(x):\n    return shutil.get_terminal_size().columns - x",
            ),
            (
                Lang::Python,
                "def f(x):\n    return shutil.disk_usage(x).free",
            ),
            (Lang::Python, "def f(x):\n    return os.getloadavg()[0] * x"),
            (Lang::Python, "def f(x):\n    return shutil.which(x)"),
            (Lang::Python, "def f(x):\n    return platform.system() + x"),
            (Lang::Python, "def f(x):\n    return platform.machine() + x"),
            (
                Lang::Python,
                "def f(x):\n    return platform.python_version() + x",
            ),
            (Lang::Python, "def f(x):\n    return str(Path.home() / x)"),
            (Lang::Python, "def f(x):\n    return str(Path.cwd() / x)"),
            (Lang::Ts, "function f(x){ return process.env.HOME + x }"),
            (Lang::Ts, "function f(x){ return os.tmpdir() + x }"),
            (Lang::Ts, "function f(x){ return process.pid + x }"),
            (Lang::Ts, "function f(x){ return process.argv[1] + x }"),
            (Lang::Ts, "function f(x){ return process.argv0 + x }"),
            (
                Lang::Ts,
                "function f(x){ return process.execArgv.length + x }",
            ),
            (Lang::Ts, "function f(x){ return process.execPath + x }"),
            (Lang::Ts, "function f(x){ return os.cpus().length * x }"),
            (
                Lang::Ts,
                "function f(x){ return os.availableParallelism() * x }",
            ),
            (Lang::Ts, "function f(x){ return os.freemem() + x }"),
            (Lang::Ts, "function f(x){ return os.totalmem() + x }"),
            (Lang::Ts, "function f(x){ return os.loadavg()[0] + x }"),
            (Lang::Ts, "function f(x){ return os.uptime() + x }"),
            (Lang::Ts, "function f(x){ return os.platform() + x }"),
            (Lang::Ts, "function f(x){ return os . platform() + x }"),
            (Lang::Ts, "function f(x){ return os.networkInterfaces() }"),
            (Lang::Ts, "function f(x){ return process.platform + x }"),
            (Lang::Ts, "function f(x){ return process.arch + x }"),
            (Lang::Ts, "function f(x){ return process.version + x }"),
            (
                Lang::Ts,
                "function f(x){ return process.memoryUsage().rss + x }",
            ),
            (
                Lang::Ts,
                "function f(x){ return process.cpuUsage().user + x }",
            ),
            (Lang::Ts, "function f(x){ return path.resolve(x) }"),
            (Lang::Ts, "function f(x){ return path.posix.resolve(x) }"),
            (Lang::Ts, "function f(x){ return path.win32.resolve(x) }"),
            (
                Lang::Go,
                "func F(x string) string { return os.Getenv(\"HOME\") + x }",
            ),
            (
                Lang::Go,
                "func F(x string) string { return os.ExpandEnv(\"$HOME/\" + x) }",
            ),
            (
                Lang::Go,
                "func F(x string) string { return os.TempDir() + x }",
            ),
            (
                Lang::Go,
                "func F(x string) string { p, _ := filepath.Abs(x); return p }",
            ),
            (
                Lang::Go,
                "func F(x string) string { return strconv.Itoa(os.Getpid()) + x }",
            ),
            (
                Lang::Go,
                "func F(x int) int { return runtime.NumCPU() * x }",
            ),
            (
                Lang::Go,
                "func F(x int) int { return runtime.NumGoroutine() * x }",
            ),
            (
                Lang::Go,
                "func F(x int) uint64 { var m runtime.MemStats; runtime.ReadMemStats(&m); return m.HeapAlloc + uint64(x) }",
            ),
            (
                Lang::Go,
                "func F(x string) string { return os.Args[0] + x }",
            ),
            (Lang::Go, "func F(x int) int { return len(os.Args) + x }"),
            (
                Lang::Go,
                "func F(sep string) string { return strings.Join(os.Args[1:], sep) }",
            ),
            (
                Lang::Go,
                "func F(x string) string { u, _ := user.Current(); return u.Username + x }",
            ),
            (
                Lang::Java,
                "String f(String x){ return System.getenv(\"HOME\") + x; }",
            ),
            (
                Lang::Java,
                "String f(String x){ return System.lineSeparator() + x; }",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = System.lineSeparator() + x",
            ),
            (
                Lang::Java,
                "int f(int x){ return Runtime.getRuntime().availableProcessors() * x; }",
            ),
            (
                Lang::Java,
                "long f(long x){ return ProcessHandle.current().pid() + x; }",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = File(x).absolutePath",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = File(x).canonicalPath",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = File(x).absoluteFile.name",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = File(x).canonicalFile.name",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = Path(x).absolutePathString()",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = Path(x).absolute().toString()",
            ),
            (
                Lang::Java,
                "String f(String x){ return Paths.get(x).toAbsolutePath().toString(); }",
            ),
            (
                Lang::Java,
                "String f(String x) throws Exception { return Paths.get(x).toRealPath().toString(); }",
            ),
            (
                Lang::Java,
                "String f(String x){ return new File(x).getAbsolutePath(); }",
            ),
            (
                Lang::Java,
                "String f(String x) throws Exception { return new File(x).getCanonicalPath(); }",
            ),
            (
                Lang::Java,
                "String f(String x){ return new File(x).getAbsoluteFile().getName(); }",
            ),
            (
                Lang::Java,
                "String f(String x) throws Exception { return new File(x).getCanonicalFile().getName(); }",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = createTempFile(x, \".tmp\").toString()",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = createTempDir(x).name",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = createTempDirectory(x).toString()",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = kotlin.io.createTempDir(x).name",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = kotlin.io.path.createTempFile(x, \".tmp\").toString()",
            ),
            (
                Lang::Kotlin,
                "fun f(x: String): String = kotlin.io.path.createTempDirectory(x).toString()",
            ),
            (
                Lang::Java,
                "String f(String x) throws Exception { return File.createTempFile(x, \".tmp\").getName(); }",
            ),
            (
                Lang::Java,
                "String f(String x) throws Exception { return Files.createTempFile(x, \".tmp\").toString(); }",
            ),
            (
                Lang::Java,
                "String f(String x) throws Exception { return Files.createTempDirectory(x).toString(); }",
            ),
            (
                Lang::Csharp,
                "public static int F(int x) => Environment.ProcessorCount * x;",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => Dns.GetHostName() + x;",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => System.Net.Dns.GetHostName() + x;",
            ),
            (
                Lang::Csharp,
                "public static int F(int x) => Process.GetCurrentProcess().Id + x;",
            ),
            (
                Lang::Csharp,
                "public static int F(int x) => System.Diagnostics.Process.GetCurrentProcess().Id + x;",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => Path.GetFullPath(x);",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => System.IO.Path.GetFullPath(x);",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => Path.Combine(AppContext.BaseDirectory, x);",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => Path.Combine(AppDomain.CurrentDomain.BaseDirectory, x);",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => System.AppDomain.CurrentDomain.FriendlyName + x;",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => Environment.ProcessPath + x;",
            ),
            (
                Lang::Csharp,
                "public static long F(long x) => System.Environment.WorkingSet + x;",
            ),
            (
                Lang::Csharp,
                "public static string F(string x) => Environment.ExpandEnvironmentVariables(\"%HOME%\") + x;",
            ),
            (
                Lang::Csharp,
                "public static double F(int x) => TimeZoneInfo.Local.BaseUtcOffset.TotalHours + x;",
            ),
            (
                Lang::Csharp,
                "public static double F(int x) => System.TimeZoneInfo.Local.BaseUtcOffset.TotalHours + x;",
            ),
            (
                Lang::Csharp,
                "public static string F(double x) => x.ToString(\"C\", CultureInfo.CurrentCulture);",
            ),
            (
                Lang::Csharp,
                "public static string F(double x) => x.ToString(\"C\", System.Globalization.CultureInfo.CurrentCulture);",
            ),
            (
                Lang::Csharp,
                "public static string F(int x) => CultureInfo.CurrentUICulture.Name + x;",
            ),
            (Lang::Ruby, "def self.f(x)\n  ENV.fetch('HOME') + x\nend"),
            (Lang::Ruby, "def self.f(x)\n  File.join(Dir.tmpdir, x)\nend"),
            (Lang::Ruby, "def self.f(x)\n  File.join(Dir.getwd, x)\nend"),
            (Lang::Ruby, "def self.f(x)\n  File.realpath(x)\nend"),
            (Lang::Ruby, "def self.f(x)\n  Pathname.pwd + x\nend"),
            (Lang::Ruby, "def self.f(x)\n  Pathname.getwd + x\nend"),
            (
                Lang::Ruby,
                "def self.f(x)\n  File.expand_path(\"~/\" + x)\nend",
            ),
            (Lang::Ruby, "def self.f(x)\n  \"#{x}-#{$$}\"\nend"),
            (Lang::Ruby, "def self.f(x)\n  ARGV.length + x\nend"),
            (
                Lang::Ruby,
                "def self.f(x)\n  \"#{$PROGRAM_NAME}-#{x}\"\nend",
            ),
            (Lang::Ruby, "def self.f(x)\n  \"#{$0}-#{x}\"\nend"),
            (Lang::Ruby, "def self.f(x)\n  Socket.gethostname + x\nend"),
            (Lang::Php, "function f($x) { return getenv('HOME') . $x; }"),
            (Lang::Php, "function f($x) { return getenv ('HOME') . $x; }"),
            (
                Lang::Php,
                "function f($x) { return sys_get_temp_dir() . $x; }",
            ),
            (
                Lang::Php,
                "function f($x) { return memory_get_usage() + $x; }",
            ),
            (
                Lang::Php,
                "function f($x) { return memory_get_peak_usage(true) + $x; }",
            ),
            (
                Lang::Php,
                "function f($x) { return sys_getloadavg()[0] + $x; }",
            ),
            (Lang::Php, "function f($x) { return getmypid() . $x; }"),
            (Lang::Php, "function f($x) { return realpath('.') . $x; }"),
            (Lang::Php, "function f($x) { return posix_getpid() . $x; }"),
            (
                Lang::Swift,
                "public func f(_ x: String) -> String {\n    return FileManager.default.temporaryDirectory.path + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: String) -> String {\n    return NSUserName() + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: String) -> String {\n    return CommandLine.arguments[0] + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> Int {\n    return Int(CommandLine.argc) + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> Int {\n    return Int(getpid()) + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> Int {\n    return Int(getppid()) + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> Int {\n    return Int(getuid()) + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> Int {\n    return Int(geteuid()) + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: String) -> String {\n    var buf = [CChar](repeating: 0, count: 256)\n    gethostname(&buf, 256)\n    return String(cString: buf) + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: String) -> String {\n    return NSFullUserName() + x\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> Int {\n    return (TimeZone.current.secondsFromGMT() + x) / 3600\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> String {\n    return Locale.current.identifier + String(x)\n}",
            ),
            (
                Lang::Swift,
                "public func f(_ x: Int) -> Int {\n    return Calendar.autoupdatingCurrent.firstWeekday + x\n}",
            ),
            (Lang::Powershell, "function F { param($X) $env:HOME + $X }"),
            (
                Lang::Powershell,
                "function F { param($X) [System.Environment]::GetEnvironmentVariable('HOME') + $X }",
            ),
            (Lang::Powershell, "function F { param($X) $X + $PID }"),
            (Lang::Powershell, "function F { param($X) \"$X-$PID\" }"),
            (Lang::Powershell, "function F { param($X) $HOME + $X }"),
            (Lang::Powershell, "function F { param($X) $PWD.Path }"),
            (Lang::Powershell, "function F { param($X) $PSHOME }"),
            (
                Lang::Powershell,
                "function F { param($X) Join-Path $PSScriptRoot $X }",
            ),
            (Lang::Powershell, "function F { (Get-Culture).Name }"),
            (Lang::Powershell, "function F { (Get-UICulture).Name }"),
            (Lang::Powershell, "function F { Get-TimeZone }"),
            (
                Lang::Powershell,
                "function F { param($X) \"$PSCulture/$X\" }",
            ),
            (
                Lang::Powershell,
                "function F { param($X) \"$PSUICulture/$X\" }",
            ),
            (
                Lang::Powershell,
                "function F { param($X) Join-Path $HOME 'x' }",
            ),
            (Lang::Powershell, "function F { param($X) \"$HOME\\docs\" }"),
            (Lang::Powershell, "function F { param($X) \"$HOME$X\" }"),
            (Lang::Powershell, "function F { param($X) \"$PWD$X\" }"),
            (Lang::Powershell, "function F { param($X) \"$PSHOME$X\" }"),
            (
                Lang::Powershell,
                "function F { param($X) \"$PSCommandPath$X\" }",
            ),
            (
                Lang::Powershell,
                "function F { param($X) \"$PSCulture$X\" }",
            ),
            (
                Lang::Powershell,
                "function F { param($X) \"$PSUICulture$X\" }",
            ),
            (Lang::Powershell, "function F { param($X) \"$PID$X\" }"),
            (
                Lang::Powershell,
                "function F { param($X) [IO.Path]::GetTempPath() + $X }",
            ),
            (
                Lang::Powershell,
                "function F { param($X) [IO.Path]::GetFullPath($X) }",
            ),
            (Lang::Powershell, "function F { param($X) Resolve-Path $X }"),
            (Lang::Powershell, "function F { param($X) Convert-Path $X }"),
            (
                Lang::C,
                "int f(int x) {\n    return getenv(\"HOME\") ? x : 0;\n}",
            ),
            (
                Lang::C,
                "int f(int x) {\n    return getenv (\"HOME\") ? x : 0;\n}",
            ),
            (
                Lang::C,
                "int f(int x) {\n    return secure_getenv(\"HOME\") ? x : 0;\n}",
            ),
            (
                Lang::C,
                "int f(int x) {\n    char buf[64];\n    gethostname(buf, sizeof buf);\n    return buf[0] + x;\n}",
            ),
            (Lang::C, "int f(int x) {\n    return (int)getppid() + x;\n}"),
            (Lang::C, "int f(int x) {\n    return (int)geteuid() + x;\n}"),
            (
                Lang::C,
                "int f(int x) {\n    char buf[PATH_MAX];\n    return realpath(x, buf) ? (int)strlen(buf) : -1;\n}",
            ),
            (
                Lang::C,
                "long f(int x) {\n    return sysconf(_SC_NPROCESSORS_ONLN) * x;\n}",
            ),
        ];
        for (lang, code) in env {
            let why = reason(*lang, &["x"], code);
            assert!(
                why.as_deref().is_some_and(|w| w.contains("environment")),
                "{lang:?}: {why:?}"
            );
        }
        for body in [
            "return x.absoluteValue",
            "return x.absolutePathLength",
            "return x.absoluteFileCount",
            "return abs(x)",
        ] {
            let code = format!("fun f(x: String): Int {{ {body} }}");
            assert_eq!(reason(Lang::Kotlin, &["x"], &code), None, "{body}");
        }
        for body in [
            "return Date(timeIntervalSinceNow: 60).timeIntervalSince1970",
            "return Date.timeIntervalSinceReferenceDate",
            "return String(describing: ContinuousClock.now)",
            "return String(describing: ContinuousClock().now)",
            "return String(describing: SuspendingClock.now)",
            "return String(describing: SuspendingClock().now)",
            "return time(nil)",
            "return CACurrentMediaTime()",
            "return NSDate().timeIntervalSince1970",
        ] {
            let code = format!("public func f() -> Double {{\n    {body}\n}}");
            assert!(reason(Lang::Swift, &[], &code).is_some(), "{body}");
        }
        let uuid = "public func f() -> String {\n    return NSUUID().uuidString\n}";
        assert!(reason(Lang::Swift, &[], uuid).is_some(), "NSUUID");
        for body in [
            "return Date(timeIntervalSince1970: x).timeIntervalSince1970",
            "return Date(timeIntervalSinceReferenceDate: x).timeIntervalSince1970",
            "return when.timeIntervalSinceReferenceDate",
            "return someDate.timeIntervalSinceReferenceDate",
            "return runtime(nil)",
            "return ContinuousClock.nowOffset",
            "return SuspendingClock().nowish",
            "return Date.timeIntervalSinceReferenceDateCached",
        ] {
            let code = format!("public func f() -> Double {{\n    {body}\n}}");
            assert_eq!(reason(Lang::Swift, &[], &code), None, "{body}");
        }
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($X) $PidFile + $X }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($homeScore) $homeScore + 1 }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($pwdLength) $pwdLength - 1 }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($pshomeBackup) $pshomeBackup }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($PSScriptRootBackup) $PSScriptRootBackup }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($PSCultureName) $PSCultureName }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($PSUICultureName) $PSUICultureName }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($X) \"$X-`$PID\" }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param($home_Score) $home_Score + 1 }"
            ),
            None
        );
        for code in [
            "function Get-DateFormat { 'yyyy' }",
            "function Get-Date-Format { 'yyyy' }",
            "function Format-Get-Date { 'yyyy' }",
            "function F { param($X) Get-LocationLabel -City $X }",
            "function F { param($X) Resolve-PathSafe $X }",
            "function F { param($X) Convert-PathSafe $X }",
            "function Get-RandomSeedHelp { 'pass -SetSeed 42' }",
            "function New-GuidFormatter { 'hex' }",
        ] {
            assert_eq!(reason(Lang::Powershell, &[], code), None, "{code}");
        }
        for code in [
            "function F { Get-Date }",
            "function F { Get-Date -Format o }",
            "function F { (Get-Date).Year }",
        ] {
            assert!(reason(Lang::Powershell, &[], code).is_some(), "{code}");
        }
        assert_eq!(
            reason(
                Lang::Powershell,
                &[],
                "function F { param([string]$x) ${Resolve-Path} = $x; ${Resolve-Path} }"
            ),
            None
        );
        assert_eq!(
            reason(Lang::Ts, &[], "function f(x){ return process.pidfd + x }"),
            None
        );
        assert!(
            reason(
                Lang::Go,
                &[],
                "func Left() int64 {\n\treturn int64(time.Until(deadline).Seconds())\n}\n"
            )
            .is_some()
        );
        for body in [
            "func File() string {\n\tf, _ := os.CreateTemp(\"\", \"job-*.txt\")\n\tdefer f.Close()\n\treturn f.Name()\n}\n",
            "func Dir() string {\n\td, _ := os.MkdirTemp(\"\", \"job-*\")\n\treturn d\n}\n",
            "func OldFile() string {\n\tf, _ := ioutil.TempFile(\"\", \"job-*\")\n\treturn f.Name()\n}\n",
            "func OldDir() string {\n\td, _ := ioutil.TempDir(\"\", \"job-*\")\n\treturn d\n}\n",
        ] {
            assert!(reason(Lang::Go, &[], body).is_some(), "{body}");
        }
        assert_eq!(
            reason(
                Lang::Go,
                &[],
                "func F() string {\n\treturn bios.CreateTemp(\"x\")\n}\n"
            ),
            None
        );
        assert!(reason(Lang::Python, &[], "def f():\n    return time.time()").is_some());
        for body in ["time.strftime('%Y')", "datetime.today()"] {
            let code = format!("def f():\n    return {body}");
            assert!(reason(Lang::Python, &[], &code).is_some(), "{body}");
        }
        assert!(
            reason(
                Lang::Csharp,
                &[],
                "public static long Ticks() => global::System.DateTime.UtcNow.Ticks;"
            )
            .is_some()
        );
        for code in [
            "public static long Uptime() => Environment.TickCount64;",
            "public static long Stamp() => System.Diagnostics.Stopwatch.GetTimestamp();",
            "public static long Now() => TimeProvider.System.GetUtcNow().ToUnixTimeSeconds();",
            "public static long Now() => System.TimeProvider.System.GetUtcNow().ToUnixTimeSeconds();",
            "public static string Scratch() => Path.GetRandomFileName();",
            "public static string Temp() => System.IO.Path.GetTempFileName();",
            "public static Guid Id() => Guid.CreateVersion7();",
            "public static Guid Id() => System.Guid.CreateVersion7();",
        ] {
            assert!(reason(Lang::Csharp, &[], code).is_some(), "{code}");
        }
        for code in [
            "public static long Ticks() => clock.DateTime.Now.Ticks;",
            "public static long Ticks() => MySystem.DateTime.Now.Ticks;",
            "public static long Now(TimeProvider provider) => provider.GetUtcNow().ToUnixTimeSeconds();",
            "public static long Now() => TimeProvider.Systematic.GetUtcNow().ToUnixTimeSeconds();",
        ] {
            assert_eq!(reason(Lang::Csharp, &[], code), None, "{code}");
        }
        assert_eq!(
            reason(
                Lang::Php,
                &[],
                "function stamp(): int {\n    return Calendar::time();\n}\n"
            ),
            None
        );
        assert!(
            reason(
                Lang::Php,
                &[],
                "function stamp(): int {\n    return time();\n}\n"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::Php,
                &[],
                "function stamp(): int {\n    return \\time();\n}\n"
            )
            .is_some()
        );
        assert_eq!(
            reason(
                Lang::Php,
                &[],
                "function stamp(): int {\n    return Calendar ::time();\n}\n"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Php,
                &[],
                "function stamp(): int {\n    return Calendar\n        ::time();\n}\n"
            ),
            None
        );
        for code in [
            "function f($p) {\n    return $p->realpath('.');\n}\n",
            "function f() {\n    return Files::realpath('.');\n}\n",
        ] {
            assert_eq!(reason(Lang::Php, &[], code), None, "{code}");
        }
        assert!(reason(Lang::Ruby, &[], "def self.roll\n  Kernel::rand(6)\nend\n").is_some());
        assert!(
            observed(Lang::Ruby, &[], "def self.say\n  Kernel::puts(1)\nend\n").prints,
            "Kernel::puts prints"
        );
        assert!(reason(Lang::Ruby, &[], "def self.roll\n  Kernel.rand(6)\nend\n").is_some());
        for code in [
            "def self.roll\n  rand 1..6\nend\n",
            "def self.coin\n  rand < 0.5\nend\n",
            "def self.pick\n  (rand * 10).floor\nend\n",
            "def self.unit\n  rand\nend\n",
            "def self.roll\n  rand(1..6)\nend\n",
            "def self.roll(c)\n  c ? 0:rand(6)\nend\n",
            "def self.roll\n  mydef rand(6)\nend\n",
        ] {
            assert!(reason(Lang::Ruby, &[], code).is_some(), "{code}");
        }
        assert!(
            observed(Lang::Ruby, &[], "def self.say\n  Kernel.puts(1)\nend\n").prints,
            "Kernel.puts prints"
        );
        assert!(
            observed(
                Lang::Ruby,
                &[],
                "def self.say(w)\n  Kernel.puts w\n  w\nend\n"
            )
            .prints,
            "Kernel.puts w prints"
        );
        for code in [
            "def self.roll(x)\n  x.rand(6)\nend\n",
            "def self.roll\n  Foo.rand(6)\nend\n",
            "def self.roll\n  MyKernel.rand(6)\nend\n",
            "def self.roll\n  Foo.rand 6\nend\n",
            "def self.roll(x)\n  x.rand\nend\n",
            "def self.tag(brand)\n  brand\nend\n",
            "def self.seed(rand_seed)\n  rand_seed + 1\nend\n",
            "def self.opts(n)\n  { rand: n }\nend\n",
            "def self.call(n)\n  go(rand: n)\nend\n",
            "def self.name\n  :rand\nend\n",
        ] {
            assert_eq!(reason(Lang::Ruby, &[], code), None, "{code}");
        }
        assert!(
            reason(
                Lang::Swift,
                &[],
                "public func ticks() -> UInt64 {\n    return DispatchTime.now().uptimeNanoseconds\n}\n"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::C,
                &[],
                "long stamp(void) { return (long) time (NULL); }\n"
            )
            .is_some()
        );
        for code in [
            "long now_ns(void) {\n    struct timespec ts;\n    clock_gettime(CLOCK_MONOTONIC, &ts);\n    return ts.tv_sec;\n}\n",
            "long now_us(void) {\n    struct timeval tv;\n    gettimeofday(&tv, 0);\n    return tv.tv_sec;\n}\n",
            "long now_c11(void) {\n    struct timespec ts;\n    timespec_get(&ts, TIME_UTC);\n    return ts.tv_sec;\n}\n",
            "uint64_t now_raw(void) {\n    return clock_gettime_nsec_np(CLOCK_UPTIME_RAW);\n}\n",
        ] {
            assert!(reason(Lang::C, &[], code).is_some(), "{code}");
            let facts = crate::lang::scan(Lang::C, "clock.c", code);
            assert!(
                facts
                    .risks
                    .contains_key(&crate::risks::Risk::ClockAndRandom),
                "{code}: {:?}",
                facts.risks
            );
        }
        assert!(reason(Lang::Ruby, &[], "def self.roll\n  Random::rand(6)\nend\n").is_some());
        for (body, needle) in [
            ("DateTime.now.strftime('%Y-%m-%d')", "DateTime.now"),
            ("::DateTime.now", "DateTime.now"),
            ("return ::DateTime.now", "DateTime.now"),
            ("sprintf ::DateTime.now.to_s", "DateTime.now"),
            ("Time.now!=Time.at(0)", "Time.now"),
            (
                "if ::DateTime.now.year > 2000\n    1\n  end",
                "DateTime.now",
            ),
            (
                "Process.clock_gettime(Process::CLOCK_MONOTONIC)",
                "Process.clock_gettime",
            ),
            (
                "::Process.clock_gettime Process::CLOCK_MONOTONIC",
                "Process.clock_gettime",
            ),
            ("Time.current.strftime('%Y-%m-%d')", "Time.current"),
            ("::Time.current", "Time.current"),
            ("unless ::Time.current.nil?\n    1\n  end", "Time.current"),
        ] {
            let code = format!("def self.f\n  {body}\nend\n");
            let why = reason(Lang::Ruby, &[], &code);
            assert!(
                why.as_deref()
                    .is_some_and(|w| w.contains("clock") && w.contains(needle)),
                "{body}: {why:?}"
            );
        }
        for body in [
            "MyDateTime.now",
            "my_time.current",
            "MyTime.current",
            "other_process.clock_gettime(Process::CLOCK_MONOTONIC)",
            "OtherProcess.clock_gettime(Process::CLOCK_MONOTONIC)",
            "Foo::DateTime.now",
            "Foo::Process.clock_gettime(Process::CLOCK_MONOTONIC)",
            "Foo::Time.current",
            "Time.current_offset",
            "DateTime.nowhere",
            "Process.clock_gettime_cached(Process::CLOCK_MONOTONIC)",
            "Time.current?",
            "Time.current!",
            "DateTime.now?",
        ] {
            let code = format!("def self.f\n  {body}\nend\n");
            assert_eq!(reason(Lang::Ruby, &[], &code), None, "{body}");
        }
        assert_eq!(
            reason(
                Lang::Java,
                &[],
                "class X { static int GregorianCalendar() { return 1; } }"
            ),
            None
        );
        for body in [
            "new GregorianCalendar()",
            "new java.util.GregorianCalendar()",
        ] {
            let code = format!("class Stamp {{ static Object f() {{ return {body}; }} }}");
            assert!(reason(Lang::Java, &[], &code).is_some(), "{body}");
        }
        let fixed =
            "class Stamp { static Object f() { return new GregorianCalendar(2024, 0, 1); } }";
        assert_eq!(reason(Lang::Java, &[], fixed), None);
        for call in [
            "Calendar.getInstance()",
            "Calendar.getInstance(TimeZone.getTimeZone(\"UTC\"))",
            "java.util.Calendar.getInstance()",
        ] {
            for (lang, code) in [
                (
                    Lang::Java,
                    format!("static Object f(Object x) {{\n    return {call};\n}}\n"),
                ),
                (Lang::Kotlin, format!("fun f(x: Int): Any = {call}\n")),
            ] {
                assert!(reason(lang, &[], &code).is_some(), "{lang:?}: {call}");
            }
        }
        for call in ["Scheduler.getInstance()", "MyCalendar.getInstance()"] {
            let java = format!("static Object f(Object x) {{\n    return {call};\n}}\n");
            assert_eq!(reason(Lang::Java, &[], &java), None, "{call}");
            let kotlin = format!("fun f(x: Int): Any = {call}\n");
            assert_eq!(reason(Lang::Kotlin, &[], &kotlin), None, "{call}");
        }
        for (lang, file, code) in [
            (
                Lang::Java,
                "Stamp.java",
                "class Stamp { static long f() { return new Date().getTime(); } }",
            ),
            (
                Lang::Java,
                "Stamp.java",
                "class Stamp { static long f() { return new java.util.Date().getTime(); } }",
            ),
            (
                Lang::Kotlin,
                "Clock.kt",
                "fun epochSeconds(): Long = Date().time / 1000\n",
            ),
        ] {
            assert!(reason(lang, &[], code).is_some(), "{lang:?}: {code}");
            let facts = crate::lang::scan(lang, file, code);
            assert!(
                facts
                    .risks
                    .contains_key(&crate::risks::Risk::ClockAndRandom),
                "{code}: {:?}",
                facts.risks
            );
        }
        assert_eq!(
            reason(
                Lang::Java,
                &[],
                "class Stamp { static long f() { return Stamp.Date(); } }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Java,
                &[],
                "class Stamp { static long f(long ms) { return new Date(ms).getTime(); } }"
            ),
            None
        );
        for (lang, code) in [
            (
                Lang::Kotlin,
                "fun roll(): Int = listOf(6).map { n -> Random.nextInt(n) }.first()\n",
            ),
            (
                Lang::Kotlin,
                "fun roll(): Int = when (6) {\n    0 -> 0\n    else -> Random.nextInt(6)\n}\n",
            ),
            (
                Lang::Java,
                "static long stamp() {\n    LongSupplier s = () -> System.currentTimeMillis();\n    return s.getAsLong();\n}\n",
            ),
        ] {
            assert!(reason(lang, &[], code).is_some(), "{lang:?}: {code}");
        }
        assert_eq!(
            reason(
                Lang::Php,
                &[],
                "function stamp(Request $request): string {\n    return $request\n        ->date('from');\n}\n"
            ),
            None
        );
        for body in [
            "time.time_ns()",
            "time.perf_counter()",
            "os.urandom(8)",
            "tempfile.mkstemp()",
            "tempfile.mkdtemp()",
            "tempfile.mktemp()",
            "tempfile.NamedTemporaryFile()",
            "tempfile.TemporaryDirectory()",
            "tempfile.SpooledTemporaryFile()",
            "os.getrandom(8)",
        ] {
            let code = format!("def f():\n    return {body}\n");
            assert!(reason(Lang::Python, &[], &code).is_some(), "{body}");
        }
        assert!(
            reason(
                Lang::Python,
                &[],
                "def f():\n    with tempfile.TemporaryDirectory() as d:\n        return d\n"
            )
            .is_some()
        );
        assert_eq!(
            reason(
                Lang::Python,
                &[],
                "def f():\n    return my_tempfile.mktemp_name()\n"
            ),
            None
        );
        for body in [
            "time.process_time()",
            "time.process_time_ns()",
            "time.thread_time()",
            "time.thread_time_ns()",
            "time.clock_gettime(time.CLOCK_MONOTONIC)",
            "time.clock_gettime_ns(time.CLOCK_REALTIME)",
        ] {
            let code = format!("def f():\n    return {body}\n");
            assert!(reason(Lang::Python, &[], &code).is_some(), "{body}");
        }
        for body in ["x.Date()", "toDate()"] {
            let code = format!("export function f() {{\n  return {body}\n}}\n");
            assert_eq!(reason(Lang::Ts, &[], &code), None, "{body}");
        }
        for code in [
            "<?php
function f(): string { return 'year: ' . date('Y'); }
",
            "<?php
function f(): string {
    return 'year: ' .
        date('Y');
}
",
        ] {
            assert!(reason(Lang::Php, &[], code).is_some(), "{code}");
        }
        for body in [
            "process.hrtime.bigint()",
            "crypto.randomInt(6)",
            "crypto.randomFillSync(buf)",
            "crypto.randomFill(buf)",
            "Date().slice(4, 15)",
            "[...Date()].length",
            "Math.floor(process.uptime())",
        ] {
            let code = format!("export function f() {{\n  return {body}\n}}\n");
            assert!(reason(Lang::Ts, &[], &code).is_some(), "{body}");
        }
        assert!(
            reason(
                Lang::C,
                &[],
                "int pick(void) {\n    return (int)arc4random_uniform(6) + 1;\n}\n"
            )
            .is_some()
        );
        for call in [
            "getentropy(&s, sizeof s)",
            "getrandom(&s, sizeof s, 0)",
            "mkstemp(name)",
            "mkdtemp(name)",
            "mktemp(name)",
            "tmpnam(NULL)",
            "tempnam(0, 0)",
        ] {
            let code = format!(
                "unsigned int seed(void) {{\n    unsigned int s = 0;\n    {call};\n    return s;\n}}\n"
            );
            assert!(reason(Lang::C, &[], &code).is_some(), "{call}");
        }
        assert_eq!(
            reason(
                Lang::C,
                &[],
                "int f(int n) {\n    return my_tmpnam_len(n);\n}\n"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Python,
                &["t"],
                "def f(t):\n    return t + time.time()"
            ),
            None
        );
        let state = reason(
            Lang::Python,
            &[],
            "def counter():\n    global n\n    n += 1\n    return n",
        );
        assert!(state.is_some_and(|w| w.contains("state")));
        assert!(
            reason(
                Lang::Php,
                &["x"],
                "function scaled($x) { return $x * $GLOBALS['rate']; }"
            )
            .is_some_and(|w| w.contains("state") && w.contains("$GLOBALS"))
        );
        assert!(
            reason(
                Lang::Php,
                &[],
                "function bump() { return $GLOBALS['n']++; }"
            )
            .is_some_and(|w| w.contains("state") && w.contains("$GLOBALS"))
        );
        assert_eq!(
            reason(
                Lang::Php,
                &["x"],
                "function f($x) { return $GLOBALS_X['rate'] * $x; }"
            ),
            None
        );
        assert!(reason(Lang::Ruby, &[], "def self.bump\n  @count += 1\nend").is_some());
        assert_eq!(
            reason(
                Lang::Python,
                &["x"],
                "def f(x):\n    # os.environ\n    return 'os.environ' + x"
            ),
            None
        );
    }

    #[test]
    fn swift_libc_clock_random_and_in_place_shuffle_are_found() {
        for call in [
            "Int(rand())",
            "Int(random())",
            "clock_gettime(CLOCK_REALTIME, &ts)",
            "clock_gettime_nsec_np(CLOCK_REALTIME)",
            "gettimeofday(&tv, nil)",
            "time(&t)",
            "xs.shuffle()",
            "SystemRandomNumberGenerator()",
        ] {
            let code = format!(
                "func f(_ x: Int) -> Int {{\n    var xs = [1, 2]\n    _ = {call}\n    return x\n}}\n"
            );
            assert!(reason(Lang::Swift, &[], &code).is_some(), "{call}");
        }
        let code =
            "func now() -> UInt64 {\n    return clock_gettime_nsec_np(CLOCK_UPTIME_RAW)\n}\n";
        assert!(
            crate::lang::scan(Lang::Swift, "Clock.swift", code)
                .risks
                .contains_key(&crate::risks::Risk::ClockAndRandom)
        );
        for call in ["operand(x)", "mytime(&t)", "brandom(x)"] {
            let code = format!("func f(_ x: Int) -> Int {{\n    return {call}\n}}\n");
            assert_eq!(reason(Lang::Swift, &[], &code), None, "{call}");
        }
    }

    #[test]
    fn a_typescript_export_that_reads_the_process_identity_is_not_portable() {
        for call in ["getuid", "geteuid", "getgid", "getegid", "getgroups"] {
            let code =
                format!("function f(x: number): number {{\n  return process.{call}() + x\n}}\n");
            let why = reason(Lang::Ts, &[], &code).unwrap_or_else(|| panic!("{call}: {code}"));
            assert!(why.contains(&format!("`process.{call}`")), "{call}: {why}");
        }
        for code in [
            "function f(x){ return process.pidfd + x }",
            "function f(x){ return process.argvParser + x }",
            "function f(x){ return options.process.argv[0] + x }",
            "function f(x){ return process.getuidAll() + x }",
            "function f(x){ return handler.process.getuid() + x }",
            "function f(x){ return registry.process.gid + x }",
            "function f(x){ return myprocess.platform + x }",
            "function f(x){ return handler.process.memoryUsage() + x }",
            "function f(x){ return process.platformName + x }",
        ] {
            assert_eq!(reason(Lang::Ts, &[], code), None, "{code}");
        }
    }

    #[test]
    fn every_typescript_process_call_bridge_keeps_is_a_risk_in_the_scan() {
        use crate::risks::Risk;

        let mut checked = 0;
        for needle in environment(Lang::Ts) {
            let Some(name) = needle.strip_prefix("process.") else {
                continue;
            };
            let call = match name.strip_suffix('(') {
                Some(name) => format!("process.{name}()"),
                None => format!("process.{name}"),
            };
            let code = format!("export const a = () => {call}");
            let facts = crate::ts::scan::scan("t.ts", &code);
            assert!(
                facts.risks.contains_key(&Risk::SharedState),
                "{code}: {:?}",
                facts.risks
            );
            checked += 1;
        }
        assert!(checked > 0, "no `process.` needle left to check");
    }

    #[test]
    fn every_php_process_identity_call_reads_the_machine() {
        let egid = "function f($x) { return posix_getegid() . $x; }";
        let why = reason(Lang::Php, &["x"], egid);
        assert!(
            why.as_deref()
                .is_some_and(|why| why.contains("environment")),
            "{why:?}"
        );
        let identity: Vec<&str> = environment(Lang::Php)
            .iter()
            .copied()
            .filter(|needle| needle.starts_with("posix_get") && needle.ends_with('('))
            .collect();
        assert!(identity.len() > 5, "{identity:?}");
        for needle in identity {
            let name = call_name(needle);
            let code = format!("function f($x) {{ return {name}() . $x; }}");
            let why = reason(Lang::Php, &["x"], &code);
            assert!(
                why.as_deref()
                    .is_some_and(|why| why.contains("environment")),
                "{name}: {why:?}"
            );
            for longer in [format!("{name}x"), format!("my_{name}")] {
                let code = format!("function f($x) {{ return {longer}() . $x; }}");
                assert_eq!(reason(Lang::Php, &["x"], &code), None, "{longer}");
            }
        }
    }

    #[test]
    fn php_tempnam_makes_a_new_name_on_every_call() {
        let code = "<?php\nfunction f() { return tempnam(__DIR__, 'job_'); }\n";
        let why = reason(Lang::Php, &[], code);
        assert!(
            why.as_deref()
                .is_some_and(|why| why.contains("clock or randomness")),
            "{why:?}"
        );
        let facts = crate::lang::scan(Lang::Php, "x.php", code);
        assert!(
            facts
                .risks
                .contains_key(&crate::risks::Risk::ClockAndRandom),
            "{:?}",
            facts.risks
        );
        for call in [
            "mytempnam(__DIR__, 'job_')",
            "$tmp->tempnam(__DIR__, 'job_')",
            "Kernel::tempnam(__DIR__, 'job_')",
            "Random::tempnam(__DIR__, 'job_')",
            "$classes[0]::tempnam(__DIR__, 'job_')",
        ] {
            let code = format!("<?php\nfunction f() {{ return {call}; }}\n");
            assert_eq!(reason(Lang::Php, &[], &code), None, "{call}");
        }
        assert!(
            reason(
                Lang::Php,
                &[],
                "<?php\nfunction f() { return \\tempnam(__DIR__, 'job_'); }\n"
            )
            .is_some()
        );
        let concat = "<?php\nfunction f() { return 'job: '.tempnam(__DIR__, 'job_'); }\n";
        assert!(reason(Lang::Php, &[], concat).is_some(), "concat");
        let callable = "<?php\nfunction f() { $maker = tempnam(...); return 1; }\n";
        assert_eq!(
            reason(Lang::Php, &[], callable),
            None,
            "first-class callable"
        );
        let unpack = "<?php\nfunction f() { return tempnam(...$args); }\n";
        assert!(
            reason(Lang::Php, &[], unpack).is_some(),
            "argument unpacking"
        );
        let invoked = "<?php\nfunction f() { return (time(...))(); }\n";
        assert!(
            reason(Lang::Php, &[], invoked).is_some(),
            "immediately invoked callable"
        );
    }

    #[test]
    fn a_function_that_reads_the_process_groups_is_not_portable() {
        let cases = [
            (
                Lang::Go,
                "func F(x int) int { g, _ := os.Getgroups(); return len(g) + x }",
            ),
            (
                Lang::Php,
                "function f($x) { return count(posix_getgroups()) + $x; }",
            ),
            (
                Lang::C,
                "int f(int x) {\n    gid_t g[64];\n    return getgroups(64, g) + x;\n}",
            ),
        ];
        for (lang, code) in cases {
            let why = reason(lang, &["x"], code);
            assert!(
                why.as_deref()
                    .is_some_and(|why| why.contains("environment")),
                "{lang:?}: {why:?}"
            );
        }
        for (lang, code) in [
            (Lang::Go, "func F(x int) int { return cfg.Getgroups() + x }"),
            (
                Lang::Php,
                "function f($x) { return my_posix_getgroups() + $x; }",
            ),
            (Lang::C, "int f(int x) {\n    return my_getgroups(x);\n}"),
        ] {
            assert_eq!(reason(lang, &["x"], code), None, "{lang:?}: {code}");
        }
    }

    #[test]
    fn powershell_dotnet_clock_and_random_reads() {
        use crate::risks::Risk;

        let cases = [
            ("[GUID]:: NewGuid()", true),
            ("[System.Guid]::NewGuid()", true),
            ("[Random]::new().Next(6)", true),
            ("[System.Random]::new().Next(6)", true),
            ("(New-Object System.Random).Next(6)", true),
            ("[Diagnostics.Stopwatch]::StartNew()", true),
            ("[System.Diagnostics.Stopwatch]::GetTimestamp()", true),
            ("[IO.Path]::GetRandomFileName()", true),
            ("[System.IO.Path]::GetRandomFileName()", true),
            ("[IO.Path]::GetTempFileName()", true),
            ("[System.IO.Path]::GetTempFileName()", true),
            ("(New-TemporaryFile).FullName", true),
            ("New-TemporaryFileName", false),
            ("[System.Random]::new(42).Next(6)", false),
            ("(New-Object System.Random -ArgumentList 42).Next(6)", false),
            ("[Diagnostics.Stopwatch]::IsHighResolution", false),
            ("New-Object System.Randomizer", false),
            ("'[GUID]::NewGuid()'", false),
        ];
        for (expression, reads) in cases {
            let code = format!("function F {{ return {expression} }}");
            let why = reason(Lang::Powershell, &[], &code);
            assert_eq!(
                why.as_deref()
                    .is_some_and(|s| s.contains("clock or randomness")),
                reads,
                "{expression}: {why:?}"
            );

            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(Lang::Powershell, &code, &mut facts);
            assert_eq!(
                facts.risks.contains_key(&Risk::ClockAndRandom),
                reads,
                "{expression}"
            );
        }
    }

    #[test]
    fn powershell_here_strings_only_scan_executable_code() {
        let cases: &[(&str, &[u32])] = &[
            ("@'\n[Guid]::NewGuid()\n'@\n", &[]),
            ("@\"\r\n[Guid]::NewGuid()\r\n\"@\r\n", &[]),
            ("@\"\n`$([Guid]::NewGuid())\n\"@\n", &[]),
            ("@\"\n$([Guid]::NewGuid())\n\"@\n", &[2]),
            ("@'\n[Guid]::NewGuid()\n'@\n[Guid]::NewGuid()\n", &[4]),
        ];
        for (code, lines) in cases {
            powershell_random_read_lines(code, lines);
        }
    }

    #[test]
    fn powershell_new_object_seed_across_continuations() {
        powershell_random_read_lines(
            "(New-Object System.Random `\n    -ArgumentList 42).Next()",
            &[],
        );
        powershell_random_read_lines("(New-Object System.Random `\r\n    ).Next()", &[1]);
        powershell_random_read_lines("New-Object System.Random\n42", &[1]);
    }

    #[test]
    fn powershell_new_object_seed_in_positional_array() {
        powershell_random_read_lines("(New-Object System.Random @(42)).Next()", &[]);
        powershell_random_read_lines("(New-Object System.Random @( )).Next()", &[1]);
    }

    fn powershell_random_read_lines(code: &str, lines: &[u32]) {
        use crate::risks::Risk;

        let why = reason(Lang::Powershell, &[], code);
        assert_eq!(why.is_some(), !lines.is_empty(), "{code}: {why:?}");
        let mut facts = crate::ts::scan::FileFacts::default();
        scan_risks(Lang::Powershell, code, &mut facts);
        assert_eq!(
            facts
                .risks
                .get(&Risk::ClockAndRandom)
                .map_or(&[][..], Vec::as_slice),
            lines,
            "{code}"
        );
    }

    #[test]
    fn a_randomizer_is_random_without_parentheses_but_a_longer_name_is_not() {
        for code in [
            "function f() { return (new \\Random\\Randomizer)->getInt(1, 6); }",
            "function f() { return (new Randomizer())->getInt(1, 6); }",
        ] {
            assert!(reason(Lang::Php, &[], code).is_some(), "{code}");
        }
        let code = "function f() { return (new RandomizerFactory())->name(); }";
        assert_eq!(reason(Lang::Php, &[], code), None, "{code}");
    }

    #[test]
    fn scans_list_environment_clock_and_hash_order_in_every_spelling() {
        use crate::risks::Risk;
        for (lang, path, code) in [
            (
                Lang::Swift,
                "T.swift",
                "func f() -> Date { return Date() }\n",
            ),
            (Lang::Powershell, "Stamp.psm1", "function F { Get-Date }\n"),
        ] {
            let facts = crate::lang::scan(lang, path, code);
            assert_eq!(
                facts.risks.get(&Risk::ClockAndRandom),
                Some(&vec![1]),
                "{lang:?}: {code}"
            );
        }
        let cases: &[(Lang, &str, &str, Risk)] = &[
            (
                Lang::Csharp,
                "Dice.cs",
                "namespace A;\npublic static class D {\n    public static int Roll() => Random.Shared.Next(1, 7);\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "Dice.cs",
                "namespace A;\npublic static class D {\n    public static int Roll() => new System.Random().Next(1, 7);\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "Dice.cs",
                "namespace A;\npublic static class D {\n    public static int Roll() => RandomNumberGenerator.GetInt32(1, 7);\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "Dice.cs",
                "namespace A;\npublic static class D {\n    public static int Roll() { Random rng = new(); return rng.Next(1, 7); }\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "Dice.cs",
                "namespace A;\npublic static class D {\n    public static int Roll() { Random? rng = new(); return rng!.Next(1, 7); }\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "Dice.cs",
                "namespace A;\npublic static class D {\n    public static int Roll() { using RandomNumberGenerator rng = Make(); return rng.GetHashCode(); }\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "Stamp.cs",
                "namespace A;\npublic static class S {\n    public static long Full() => System.DateTime.Now.Ticks;\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "Stamp.cs",
                "namespace A;\npublic static class S {\n    public static string Home(string n) => System.Environment.GetEnvironmentVariable(\"HOME\") + n;\n}\n",
                Risk::SharedState,
            ),
            (
                Lang::Csharp,
                "Stamp.cs",
                "namespace A;\npublic static class S {\n    public static string Here(string n) => System.IO.Directory.GetCurrentDirectory() + n;\n}\n",
                Risk::SharedState,
            ),
            (
                Lang::Csharp,
                "Stamp.cs",
                "namespace A;\npublic static class S {\n    public static string Tmp(string n) => global::System.IO.Path.GetTempPath() + n;\n}\n",
                Risk::SharedState,
            ),
            (
                Lang::C,
                "dice.c",
                "int roll(void) {\n    return (int)(random() % 6) + 1;\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::C,
                "dice.c",
                "double unit(void) {\n    return drand48();\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::C,
                "seed.c",
                "unsigned int seed(void) {\n    unsigned int s = 0;\n    getentropy(&s, sizeof s);\n    return s;\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::C,
                "scratch.c",
                "int scratch_file(void) {\n    char name[] = \"/tmp/job-XXXXXX\";\n    int fd = mkstemp(name);\n    close(fd);\n    return name[9];\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Swift,
                "Deck.swift",
                "let suits = [\"hearts\", \"spades\"]\npublic func shuffledSuits() -> [String] {\n    return suits.shuffled()\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Swift,
                "Dice.swift",
                "public func roll() -> Int {\n    return Int(arc4random_uniform(6)) + 1\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Swift,
                "Stamp.swift",
                "public func stamp() -> Double {\n    return CFAbsoluteTimeGetCurrent()\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Swift,
                "Media.swift",
                "public func mediaTime() -> Double {\n    return CACurrentMediaTime()\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "deck.rb",
                "module Deck\n  SUITS = %w[hearts spades].freeze\n  def self.shuffled_suits\n    SUITS.shuffle\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "deck.rb",
                "module Deck\n  SUITS = %w[hearts spades].freeze\n  def self.any_suit\n    SUITS.sample\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Kotlin,
                "Deck.kt",
                "fun shuffledSuits(): List<String> = listOf(\"hearts\", \"spades\").shuffled()\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Kotlin,
                "Deck.kt",
                "fun anySuit(): String = listOf(\"hearts\", \"spades\").random()\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Kotlin,
                "When.kt",
                "fun shout(s: String): String = s.uppercase(Locale.getDefault())\n",
                Risk::SharedState,
            ),
            (
                Lang::Java,
                "When.java",
                "class When { static String language() { return Locale.getDefault().getLanguage(); } }",
                Risk::SharedState,
            ),
            (
                Lang::Java,
                "Deck.java",
                "class Deck { static void f(java.util.List<String> xs) { Collections.shuffle(xs); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Java,
                "Deck.java",
                "class Deck { static java.util.List<String> f() { java.util.List<String> xs = new java.util.ArrayList<>(java.util.List.of(\"a\", \"b\")); java.util.Collections.shuffle(xs); return xs; } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Java,
                "Dice.java",
                "class Dice { static int f() { return ThreadLocalRandom.current().nextInt(1, 7); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Java,
                "Dice.java",
                "class Dice { static int f() { return new SecureRandom().nextInt(6) + 1; } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Java,
                "Dice.java",
                "class Dice { static int f() { return new java.util.Random().nextInt(6) + 1; } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Java,
                "Dice.java",
                "class Dice { static int f() { return java.util.concurrent.ThreadLocalRandom.current().nextInt(1, 7); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Java,
                "Dice.java",
                "class Dice { static int f() { return new java.security.SecureRandom().nextInt(6) + 1; } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Kotlin,
                "Dice.kt",
                "fun roll(): Int = ThreadLocalRandom.current().nextInt(6)\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Go,
                "x.go",
                "package x\nfunc F() string { return os.Getenv(\"A\") }\n",
                Risk::SharedState,
            ),
            (
                Lang::Go,
                "x.go",
                "package x\nfunc F() int64 { return time.Now().Unix() }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Go,
                "x.go",
                "package x\nfunc F() string { d, _ := os.MkdirTemp(\"\", \"job-*\"); return d }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Go,
                "x.go",
                "package x\nfunc F() int {\n\tcounts := map[string]int{}\n\tn := 0\n\tfor k, v := range counts {\n\t\tn += len(k) + v\n\t}\n\treturn n\n}\n",
                Risk::UnorderedIteration,
            ),
            (
                Lang::Java,
                "X.java",
                "class X { static String f() { return System.getenv(\"A\"); } }",
                Risk::SharedState,
            ),
            (
                Lang::Java,
                "X.java",
                "class X { static long f() { return System.currentTimeMillis(); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Java,
                "X.java",
                "import java.util.*;\nclass X { static Map<String,Integer> f() { Map<String,Integer> m = new HashMap<>(); return m; } }",
                Risk::UnorderedIteration,
            ),
            (
                Lang::Java,
                "X.java",
                "class X { static String f(String c) { return c.replaceAll(\"[\" + c + \"]\", \"\"); } }",
                Risk::DynamicRegex,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    ENV['A']\n  end\nend\n",
                Risk::SharedState,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.now.year\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    DateTime.now.year\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Process.clock_gettime(Process::CLOCK_MONOTONIC)\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.current.year\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    ::DateTime.now.year\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    ::Process.clock_gettime Process::CLOCK_MONOTONIC\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    ::Time.current.year\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    sprintf ::DateTime.now.to_s\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.now!=Time.at(0)\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.new.year\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.new().year\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.new\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.new - 60\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Ruby,
                "x.rb",
                "module M\n  def self.f\n    Time.new(in: '+09:00').hour\n  end\nend\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return getenv('A'); }\n",
                Risk::SharedState,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return date('Y'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return gmdate('Y'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return strtotime('tomorrow'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return (new DateTime())->format('Y'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return (new \\DateTimeImmutable())->format('Y'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return date_create()->format('Y'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "x.php",
                "<?php\nfunction f() { return hrtime(true); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "deck.php",
                "<?php\nfunction f(array $a) { return $a[array_rand($a)]; }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "deck.php",
                "<?php\nfunction f(array $a) { shuffle($a); return $a; }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "deck.php",
                "<?php\nfunction f() { return str_shuffle('abcdef'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "deck.php",
                "<?php\nfunction f() { return bin2hex(random_bytes(8)); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "deck.php",
                "<?php\nfunction f() { return password_hash('x', PASSWORD_DEFAULT); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "deck.php",
                "<?php\nfunction f() { return lcg_value(); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "now.php",
                "<?php\nfunction f() { return strftime('%B'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "now.php",
                "<?php\nfunction f() { return gmstrftime('%B'); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "now.php",
                "<?php\nfunction f() { return bin2hex(openssl_random_pseudo_bytes(8)); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "now.php",
                "<?php\nfunction f() { return (new \\Random\\Randomizer())->getInt(1, 6); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static string F(string n) { return Path.Combine(Directory.GetCurrentDirectory(), n); } }",
                Risk::SharedState,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static string F(string n) { return Path.Combine(Path.GetTempPath(), n); } }",
                Risk::SharedState,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static int F() { return DateTime.Now.Year; } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static long F() { return DateTimeOffset.UtcNow.ToUnixTimeSeconds(); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static long F() { return TimeProvider.System.GetUtcNow().ToUnixTimeSeconds(); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static long F() { return System.TimeProvider.System.GetUtcNow().ToUnixTimeSeconds(); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Kotlin,
                "X.kt",
                "fun f(): String? = System.getenv(\"A\")\n",
                Risk::SharedState,
            ),
            (
                Lang::Powershell,
                "x.ps1",
                "function F { $env:HOME }\n",
                Risk::SharedState,
            ),
            (
                Lang::Powershell,
                "x.ps1",
                "function F { [datetime]::UtcNow }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Powershell,
                "x.ps1",
                "function F { [datetime]::Today.DayOfWeek.ToString() }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Powershell,
                "x.ps1",
                "function F { [DateTimeOffset]::Now }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Swift,
                "x.swift",
                "func f() -> Date { return Date() }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Swift,
                "x.swift",
                "public func configPath(_ name: String) -> String {\n    return NSHomeDirectory() + \"/\" + name\n}\n",
                Risk::SharedState,
            ),
            (
                Lang::Swift,
                "x.swift",
                "public func home() -> String {\n    guard let value = getenv(\"HOME\") else { return \"\" }\n    return String(cString: value)\n}\n",
                Risk::SharedState,
            ),
        ];
        for (lang, path, code, risk) in cases {
            let facts = crate::lang::scan(*lang, path, code);
            assert!(
                facts.risks.contains_key(risk),
                "{lang:?} {code}: {:?}",
                facts.risks
            );
        }
        for (lang, path, code, risk) in [
            (
                Lang::Php,
                "src/report.php",
                "<?php\nfunction stamp(Request $request): string {\n    return $request->date('from')->format('Y-m-d');\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "src/report.php",
                "<?php\nfunction label(Config $config): string {\n    return $config->getenv('LABEL');\n}\n",
                Risk::SharedState,
            ),
            (
                Lang::Php,
                "src/report.php",
                "<?php\nfunction stamp(Request $request): string {\n    return $request-> date('from');\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Php,
                "src/password.php",
                "<?php\nfunction verify(string $hash): bool { return password_verify('x', $hash); }\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::C,
                "sched.c",
                "long elapsed(const struct clock_ops *ops, long start) {\n    return ops->time(0) - start;\n}\n",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static long F(TimeProvider provider) { return provider.GetUtcNow().ToUnixTimeSeconds(); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static long F() { return MyTimeProvider.System.GetUtcNow().ToUnixTimeSeconds(); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { static long F() { return TimeProvider.Systematic.GetUtcNow().ToUnixTimeSeconds(); } }",
                Risk::ClockAndRandom,
            ),
            (
                Lang::Csharp,
                "X.cs",
                "class X { const int RandomSeed = 42; static int F() { return RandomSeed * 2; } static bool Randomized() { return false; } }",
                Risk::ClockAndRandom,
            ),
        ] {
            let facts = crate::lang::scan(lang, path, code);
            assert!(
                !facts.risks.contains_key(&risk),
                "{lang:?} {code}: {:?}",
                facts.risks
            );
        }
        let facts = crate::lang::scan(Lang::Ruby, "x.rb", "class A\n  def f\n    @x\n  end\nend\n");
        assert!(!facts.risks.contains_key(&Risk::SharedState));
        for code in [
            "module A\n  def self.rate\n    Audio.sample_rate\n  end\nend\n",
            "module A\n  def self.n\n    DATA.samples.size\n  end\nend\n",
            "module A\n  def self.y2k_weekday\n    Time.new(2000, 1, 1).wday\n  end\nend\n",
            "module A\n  def self.weekday(y, m, d)\n    Time.new(y, m, d).wday\n  end\nend\n",
            "module A\n  def self.y2k\n    Time.new 2000, 1, 1\n  end\nend\n",
            "module A\n  def self.y2k\n    Time.new (2000)\n  end\nend\n",
            "module A\n  def self.t\n    MyDateTime.now\n  end\nend\n",
            "module A\n  def self.t\n    my_time.current\n  end\nend\n",
            "module A\n  def self.t\n    MyTime.current\n  end\nend\n",
            "module A\n  def self.t\n    other_process.clock_gettime(Process::CLOCK_MONOTONIC)\n  end\nend\n",
            "module A\n  def self.t\n    OtherProcess.clock_gettime(Process::CLOCK_MONOTONIC)\n  end\nend\n",
            "module A\n  def self.t\n    Foo::DateTime.now\n  end\nend\n",
            "module A\n  def self.t\n    Foo::Process.clock_gettime(Process::CLOCK_MONOTONIC)\n  end\nend\n",
            "module A\n  def self.t\n    Foo::Time.current\n  end\nend\n",
            "module A\n  def self.t\n    Time.current_offset\n  end\nend\n",
            "module A\n  def self.t\n    DateTime.nowhere\n  end\nend\n",
            "module A\n  def self.t\n    Process.clock_gettime_cached(Process::CLOCK_MONOTONIC)\n  end\nend\n",
            "module A\n  def self.t\n    Time.current?\n  end\nend\n",
            "module A\n  def self.t\n    DateTime.now?\n  end\nend\n",
        ] {
            let facts = crate::lang::scan(Lang::Ruby, "x.rb", code);
            assert!(
                !facts.risks.contains_key(&Risk::ClockAndRandom),
                "{code}: {:?}",
                facts.risks
            );
        }
        for code in [
            "function F { [datetime]::Parse('9 AM') }\n",
            "function F { [datetime]::Parse('9pm') }\n",
            "function F { [datetime]::Parse('12 am') }\n",
            "function F { [datetime]::ParseExact('05:30', 'mm:ss', $null) }\n",
            "function F { [datetime]::ParseExact('05.250', 'ss.fff', $null) }\n",
            "function F { [datetime]::ParseExact('9', '%H', $null) }\n",
            "function F { [datetime]::ParseExact('9', '%h', $null) }\n",
            "function F { [datetime]::ParseExact('9 ', 'H ', $null) }\n",
            "function F { [datetime]::ParseExact('5 ', 'm ', $null) }\n",
            "function F { [datetime]::ParseExact('A ', 't ', $null) }\n",
            "function F { [datetime]::ParseExact('500', 'FFF', $null) }\n",
            "function F { [datetime]::ParseExact('d9', \"'d'H\", $null) }\n",
            "function F { [datetime]::ParseExact('09:00', 'HH:mm' `\n, $null) }\n",
            "function F { [datetime]::ParseExact('9' `\n, 'H ', $null) }\n",
            "function F { [datetime]::ParseExact('9', `\n 'H ', $null) }\n",
        ] {
            let facts = crate::lang::scan(Lang::Powershell, "x.ps1", code);
            assert_eq!(
                facts.risks.get(&Risk::ClockAndRandom),
                Some(&vec![1]),
                "{code}"
            );
        }
        for code in [
            "function F { [datetime]::IsLeapYear(2024) }\n",
            "function F { [datetime]::DaysInMonth(2024, 2) }\n",
            "function F { [datetime]::Parse('2024-02-29') }\n",
            "function F { [datetime]::MinValue }\n",
            "function F { [datetime]::Parse('2024-02-29 09:00') }\n",
            "function F { [datetime]'1/2/2024' }\n",
            "function F($s) { [datetime]::Parse($s) }\n",
            "function F { # [datetime]::Parse('09:00')\n}\n",
            "function F { [datetime]::ParseExact('20240229 09:00', 'yyyyMMdd HH:mm', $null) }\n",
            "function F { [datetime]::ParseExact('09:00', 'HH:mm', $null, [Globalization.DateTimeStyles]::NoCurrentDateDefault) }\n",
            "function F { [datetime]::ParseExact('2024-02-29', 'd', $null) }\n",
            "function F { [datetime]::ParseExact('2024-02-29 09:00:00', 's', $null) }\n",
            "function F { [datetime]::ParseExact('9', 'H', $null) }\n",
            "function F { [datetime]::ParseExact('9', 'h', $null) }\n",
            "function F { [datetime]::ParseExact(\"'20240229\", \"'\\''yyyyMMdd\", $null) }\n",
            "function F { [datetime]::ParseExact('9', '', $null) }\n",
            "function F { [datetime]::ParseExact('2024', \"`u{79}`u{79}`u{79}`u{79}\", $null) }\n",
            "function F { [datetime]::ParseExact('%', '%%', $null) }\n",
            "function F { [datetime]::ParseExact('9 20240229', 'H ' + 'yyyyMMdd', $null) }\n",
            "function F { [datetime]::Parse('20240229 09:00') }\n",
            "function F { [datetime]::Parse('Sat, 18 Aug 2018 07:22:16 GMT') }\n",
            "function F { [datetime]::ParseExact('09:00', 'HH:mm', (Get-Culture), [Globalization.DateTimeStyles]::NoCurrentDateDefault) }\n",
        ] {
            let facts = crate::lang::scan(Lang::Powershell, "x.ps1", code);
            assert!(
                !facts.risks.contains_key(&Risk::ClockAndRandom),
                "{code}: {:?}",
                facts.risks
            );
        }
        assert!(
            reason(
                Lang::Powershell,
                &[],
                "function F {\n  [datetime]::Parse(\n    '09:00')\n}\n"
            )
            .is_some_and(|r| r.contains("clock"))
        );
        let facts = crate::lang::scan(
            Lang::Powershell,
            "x.ps1",
            "function F {\n  [datetime]::Parse(\n    '09:00')\n}\n",
        );
        assert_eq!(facts.risks.get(&Risk::ClockAndRandom), Some(&vec![2]));
        let facts = crate::lang::scan(
            Lang::Powershell,
            "Hours.psm1",
            "function Get-Opening {\n    return [datetime]::Parse(\n        '09:00').Ticks\n}\n\nfunction Get-Closing {\n    return [datetime]::Parse('17:30').Ticks\n}\n\nfunction Get-Double {\n    param([int]$X)\n    return $X * 2\n}\n",
        );
        assert_eq!(facts.risks.get(&Risk::ClockAndRandom), Some(&vec![2, 7]));
        let facts = crate::lang::scan(
            Lang::Powershell,
            "x.ps1",
            "function F {\n  [datetime]::ParseExact(\n    '0900',\n    'HHmm', $null)\n}\n",
        );
        assert_eq!(facts.risks.get(&Risk::ClockAndRandom), Some(&vec![2]));
        for code in [
            "function F { [datetime]::Parse('09:00') }\n",
            "function F { [datetime]'17:30' }\n",
            "function F { [datetime]:: Now }\n",
            "function F { [System.DateTime]::ParseExact(\"17:30:15\", 'HH:mm:ss', $null) }\n",
            "function F { [datetime]::ParseExact('0900', 'HHmm', $null) }\n",
            "function F { $t = [datetime]'17:30'; $NoCurrentDateDefault = 0; $t }\n",
        ] {
            let facts = crate::lang::scan(Lang::Powershell, "x.ps1", code);
            assert_eq!(
                facts.risks.get(&Risk::ClockAndRandom),
                Some(&vec![1]),
                "{code}"
            );
            assert!(
                reason(Lang::Powershell, &[], code).is_some_and(|r| r.contains("clock")),
                "{code}"
            );
        }
        let facts = crate::lang::scan(
            Lang::Ruby,
            "x.rb",
            "module A\n  def self.f\n    SUITS.dup.shuffle!\n  end\nend\n",
        );
        assert!(facts.risks.contains_key(&Risk::ClockAndRandom));
        assert!(reason(Lang::Ruby, &[], "def self.rate\n  Audio.sample_rate\nend\n").is_none());
        let facts = crate::lang::scan(
            Lang::Swift,
            "x.swift",
            "func f() -> String? { return [\"a\", \"b\"].randomElement() }\n",
        );
        assert!(facts.risks.contains_key(&Risk::ClockAndRandom));
        let facts = crate::lang::scan(
            Lang::Php,
            "src/paths.php",
            "<?php\nfunction home(string $sub): string {\n    return getenv ('HOME') . \"/\" . $sub;\n}\n",
        );
        assert_eq!(facts.risks.get(&Risk::SharedState), Some(&vec![3]));
    }

    #[test]
    fn dotnet_formats_that_throw_or_parse_are_told_apart() {
        use crate::risks::Risk;
        assert!(!is_time_only_format("\\M\\"));
        assert!(!is_time_only_format("'\\"));
        assert!(!is_time_only_format("'y"));
        assert!(!is_time_only_format("H\"m"));
        assert!(is_time_only_format("'y'"));
        assert!(is_time_only_format("\\MH"));
        assert!(is_time_only_format("\u{1F600}"));
        assert!(!is_time_only_format("d"));
        assert_eq!(powershell_unescape("HH`$").as_deref(), Some("HH$"));
        assert_eq!(powershell_unescape("HH$x"), None);
        let code = "function F { [datetime]::ParseExact('09$', \"HH`$\", $null) }\n";
        let facts = crate::lang::scan(Lang::Powershell, "x.ps1", code);
        assert_eq!(
            facts.risks.get(&Risk::ClockAndRandom),
            Some(&vec![1]),
            "{code}"
        );
        for code in [
            "function F { [datetime]::ParseExact('M', '\\M\\', $null) }\n",
            "function F { [datetime]::ParseExact('y', \"'y\", $null) }\n",
            "function F { [datetime]::ParseExact('09', \"HH$x\", $null) }\n",
        ] {
            let facts = crate::lang::scan(Lang::Powershell, "x.ps1", code);
            assert!(!facts.risks.contains_key(&Risk::ClockAndRandom), "{code}");
        }
        let facts = crate::lang::scan(
            Lang::Csharp,
            "Stamp.cs",
            "class S { static DateTime F() { return DateTime.ParseExact(\"x\", \"\\uD83D\\uDE00\", null); } }",
        );
        assert_eq!(facts.risks.get(&Risk::ClockAndRandom), Some(&vec![1]));
    }

    #[test]
    fn csharp_time_only_parse_reads_todays_date() {
        use crate::risks::Risk;
        for code in [
            "class S { static System.DateTime F() { return System.DateTime.Parse(\"09:00\"); } }",
            "class S { static DateTime F() { return DateTime.Parse(\"17:30:15\"); } }",
            "class S { static DateTimeOffset F() { return DateTimeOffset.Parse(\"09:00\"); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"0900\", \"HHmm\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"9\", \"%H\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"9\", \"%h\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"5 \", \"s \", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"9 \", \"\\u0048 \", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"\\uD83D\\uDE00 09\", \"\\uD83D\\uDE00 HH\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"%\", \"\\\\%\", null); } }",
            "class S { static DateTime F() { return DateTime.Parse(\"09:00\", CultureInfo.InvariantCulture); } }",
            "class S { static DateTime F(DateTimeStyles NoCurrentDateDefaultCulture) { return DateTime.Parse(\"09:00\", CultureInfo.InvariantCulture, NoCurrentDateDefaultCulture); } }",
        ] {
            let facts = crate::lang::scan(Lang::Csharp, "Stamp.cs", code);
            assert_eq!(
                facts.risks.get(&Risk::ClockAndRandom),
                Some(&vec![1]),
                "{code}: {:?}",
                facts.risks
            );
            assert!(
                reason(Lang::Csharp, &[], code).is_some_and(|r| r.contains("clock")),
                "{code}"
            );
        }
        assert!(
            reason(
                Lang::Csharp,
                &[],
                "class S { static DateTime F() { return DateTime.Parse(\n        \"09:00\"); } }"
            )
            .is_some_and(|r| r.contains("clock"))
        );
        for code in [
            "class S { static DateTime F() { return DateTime.Parse(\"2024-02-29 09:00\"); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"2024-02-29\", \"d\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"9\", \"H\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"9\", \"h\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"2024\", \"\\u0079\\u0079\\u0079\\u0079\", null); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"9\", \"\", null); } }",
            "class S { static DateTime F() { return DateTime.Parse(\"20240229 09:00\"); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"20240229 09:00\", \"yyyyMMdd HH:mm\", null); } }",
            "class S { static DateTime F() { return DateTime.Parse(\"09:00\", CultureInfo.InvariantCulture, DateTimeStyles.NoCurrentDateDefault); } }",
            "class S { static DateTime F() { return MyDateTime.Parse(\"09:00\"); } }",
            "class S { static DateTime F() { return DateTime.ParseExact(\"09:00 20240229\", \"HH:mm\" + \" yyyyMMdd\", null); } }",
            "class S { static DateTime F() { return DateTime.Parse(\"09:00\" + \" 2024-02-29\", CultureInfo.InvariantCulture); } }",
            "class S { static DateTime F(string s) { return DateTime.Parse(s); } }",
            "class S { static string F() { return \"DateTime.Parse(09:00)\"; } }",
            "class S { static DateTime F() { // DateTime.Parse(\"09:00\")\n        return default; } }",
        ] {
            let facts = crate::lang::scan(Lang::Csharp, "Stamp.cs", code);
            assert!(
                !facts.risks.contains_key(&Risk::ClockAndRandom),
                "{code}: {:?}",
                facts.risks
            );
            assert_eq!(reason(Lang::Csharp, &[], code), None, "{code}");
        }
    }

    #[test]
    fn value_returns() {
        assert!(has_value_return(Lang::Ts, "function f(){ return 1 }"));
        assert!(!has_value_return(
            Lang::Ts,
            "function f(){ if (x) { return; } g() }"
        ));
        assert!(!has_value_return(
            Lang::Ts,
            "function f(){ g() // return 1\n}"
        ));
        assert!(!has_value_return(Lang::Python, "def f():\n    return\n"));
        assert!(has_value_return(
            Lang::Python,
            "def f():\n    return None\n"
        ));
    }

    #[test]
    fn a_regex_literal_does_not_open_a_comment_or_a_string() {
        let cases = [
            "function f(s){ const re = /\\/*$/; return s.replace(re, '') + process.env.HOME }",
            "function f(s){ return s.split(/[/*]/).join(process.env.SEP) }",
            "function f(s){ if (/'/.test(s)) return 1; return process.env.HOME }",
            "function f(s){ return typeof s === 'string' && /\\/*/.test(s) ? process.env.A : '' }",
            "function f(x: number | undefined) { return x! / Number(process.env.N) / 2 }",
            "function f(s){ if (!/x/.test(s)) return 1; return process.env.HOME }",
        ];
        for code in cases {
            let why = reason(Lang::Ts, &["s"], code);
            assert!(
                why.as_deref().is_some_and(|w| w.contains("environment")),
                "{code}: {why:?}"
            );
        }
        assert_eq!(
            reason(
                Lang::Ts,
                &["a"],
                "function f(a){ return a / 2 + 1 / /* process.env.X */ 3 }"
            ),
            None
        );
        assert_eq!(
            reason(
                Lang::Ts,
                &["s"],
                "function f(s){ return /process.env.X/.test(s) }"
            ),
            None
        );
    }

    #[test]
    fn a_swift_raw_string_ends_at_its_own_delimiter() {
        for code in [
            r##"func f() -> Int { let s = #"He said "hi"#; print(s); return 2 }"##,
            r###"func f() -> Int { let s = ##"a "# b"##; print(s); return 2 }"###,
            r##"func f() -> Int { let s = #"a\"#; print(s); return 2 }"##,
            "func f() -> Int { let s = #\"\"\"\n  \"\"\" \"\n  \"\"\"#\n  print(s); return 2 }",
        ] {
            let why = reason(Lang::Swift, &[], code).unwrap_or_default();
            assert!(why.contains("prints"), "{code}: {why}");
        }
        for code in [
            r##"func f() -> Int { let s = #"print(1) "x" \(print(2))"#; return s.count }"##,
            r###"func f() -> Int { let s = ##"\#(print(1))"##; return s.count }"###,
        ] {
            assert_eq!(reason(Lang::Swift, &[], code), None, "{code}");
        }
        let code = r##"func f() -> Int { let s = #"a \#(print(1)) b"#; return s.count }"##;
        let why = reason(Lang::Swift, &[], code).unwrap_or_default();
        assert!(why.contains("prints"), "{code}: {why}");
    }

    #[test]
    fn a_kotlin_block_comment_runs_to_the_end_of_the_one_it_holds() {
        let nested = "/* a /* b */ println(1) */";
        let code = format!("fun f(): Int {{ {nested} return 2 }}");
        assert_eq!(reason(Lang::Kotlin, &[], &code), None, "{code}");
        assert_eq!(
            blank(Lang::Kotlin, nested).trim(),
            "",
            "{nested} is one comment"
        );
        let code = "fun f(): Int { /* a /* b */ c */ println(1); return 2 }";
        assert!(reason(Lang::Kotlin, &[], code).is_some(), "{code}");
        let code = "fun f(): Int { /* a /* b */ println(1) return 2 }";
        assert_eq!(
            reason(Lang::Kotlin, &[], code),
            None,
            "an unclosed comment runs to the end: {code}"
        );
        let code = "int f(){ /* a /* b */ System.out.println(1); */ return 2; }";
        assert!(reason(Lang::Java, &[], code).is_some(), "{code}");
        let code = "func f() -> Int { /* a /* b */ print(1) */ return 2 }";
        assert_eq!(reason(Lang::Swift, &[], code), None, "{code}");
        assert_eq!(
            blank(Lang::Swift, "/* a /* b */ print(1) */").trim(),
            "",
            "a nested Swift comment runs to its outer end"
        );
        let code = r##"func f() -> Int { let _ = #""/*", "/*", "*/""#; print(1); return 2 }"##;
        assert!(reason(Lang::Swift, &[], code).is_some(), "{code}");
    }

    #[test]
    fn deleting_from_another_name_is_not_a_mutation() {
        for code in [
            "function f(a){ const aa = {...a}; delete aa.x; return aa }",
            "function f(a){ const o = {...a}; delete o.a; return o }",
        ] {
            assert_eq!(reason(Lang::Ts, &["a"], code), None, "{code}");
        }
        assert!(
            reason(Lang::Ts, &["a"], "function f(a){ delete a.x; return 1 }")
                .is_some_and(|w| w.contains("deletes"))
        );
        assert_eq!(
            reason(
                Lang::Python,
                &["d"],
                "def f(d):\n    dd = dict(d)\n    del dd['k']\n    return dd"
            ),
            None
        );
    }

    #[test]
    fn ruby_begin_end_block_comments_are_blanked_preserving_line_numbers() {
        let src = "\
def self.pure(x)
=begin
  puts x
  ENV['HOME']
  Time.now
  @cached = x
  =end does not end when indented
=endless stays inside comment
=end
  x + 1
end

def self.after
=begin example
  ENV['HOME']
=end
  ENV['REAL']
end
";
        assert_eq!(
            reason(
                Lang::Ruby,
                &["x"],
                "def self.pure(x)\n=begin\n  puts x\n  ENV['HOME']\n  Time.now\n  @cached = x\n=end\n  x + 1\nend"
            ),
            None
        );
        let mut facts = crate::ts::scan::FileFacts::default();
        scan_risks(Lang::Ruby, src, &mut facts);
        assert_eq!(
            facts
                .risks
                .get(&crate::risks::Risk::SharedState)
                .map(Vec::as_slice),
            Some(&[17][..]),
            "{:?}",
            facts.risks
        );
        assert!(
            !facts
                .risks
                .contains_key(&crate::risks::Risk::ClockAndRandom),
            "{:?}",
            facts.risks
        );
    }

    #[test]
    fn whole_member_names_do_not_match_longer_identifiers() {
        for (lang, name, code) in [
            (
                Lang::Go,
                "os.Args",
                "func F() int { return len(os.ArgsCopy) }",
            ),
            (Lang::Ruby, "STDOUT", "def self.label\n  STDOUT_PATH\nend"),
            (Lang::Ruby, "STDERR", "def self.label\n  STDERR_LOG\nend"),
            (
                Lang::Ruby,
                "SecureRandom",
                "def self.token(x)\n  SecureRandomHelper.encode(x)\nend",
            ),
            (
                Lang::Swift,
                "ProcessInfo",
                "func name() -> String { return ProcessInfoHelper.label() }",
            ),
            (
                Lang::Php,
                "$_ENV",
                "<?php\nfunction get_val() { return $_ENV_CACHE['k']; }",
            ),
            (
                Lang::Php,
                "$_SERVER",
                "<?php\nfunction get_val() { return $_SERVER_URL; }",
            ),
        ] {
            let args: &[&str] = if code.contains("(x)") { &["x"] } else { &[] };
            assert_eq!(reason(lang, args, code), None, "{lang:?} {name}: {code}");
        }
        for code in [
            "def self.label\n  $stdout_orig\nend",
            "def self.label\n  $stderr_buf\nend",
        ] {
            let why = reason(Lang::Ruby, &[], code);
            assert!(
                why.as_deref()
                    .is_some_and(|w| w.starts_with("uses state outside its arguments (`$`)")),
                "{code}: {why:?}"
            );
        }
        assert!(reason(Lang::Ruby, &[], "def self.f\n  STDOUT.puts 1\nend").is_some());
        assert!(reason(Lang::Ruby, &[], "def self.f\n  $stderr.puts 1\nend").is_some());
        assert!(reason(Lang::Ruby, &[], "def self.f\n  SecureRandom.hex\nend").is_some());
        assert!(
            reason(
                Lang::Swift,
                &[],
                "func f() -> String { return ProcessInfo.processInfo.hostName }"
            )
            .is_some()
        );
        assert!(
            reason(
                Lang::Php,
                &[],
                "<?php\nfunction f() { return $_ENV['HOME']; }"
            )
            .is_some()
        );
    }

    #[test]
    fn fully_qualified_kotlin_io_print_is_stdout() {
        for code in [
            "fun f(x: Int): Int { println(x); return x }",
            "fun f(x: Int): Int { kotlin.io.println(x); return x }",
        ] {
            assert!(observed(Lang::Kotlin, &[], code).prints, "{code}");
        }
    }

    #[test]
    fn fully_qualified_java_charset_is_a_shared_state_risk() {
        for code in [
            "public static Object f() { return Charset.defaultCharset(); }",
            "public static Object f() { return java.nio.charset.Charset.defaultCharset(); }",
        ] {
            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(Lang::Java, code, &mut facts);
            assert!(
                facts.risks.contains_key(&crate::risks::Risk::SharedState),
                "{code}: {:?}",
                facts.risks
            );
        }
    }

    #[test]
    fn jvm_namespaces_do_not_reclassify_other_languages() {
        assert_eq!(
            reason(
                Lang::Python,
                &["kotlin", "x"],
                "def f(kotlin, x): return kotlin.random(x)"
            ),
            None
        );
        let code = "def f(kotlin, x): return kotlin.print(x)";
        assert_eq!(reason(Lang::Python, &["kotlin", "x"], code), None);
        assert!(!observed(Lang::Python, &["kotlin", "x"], code).prints);
        assert!(observed(Lang::Kotlin, &[], "kotlin.io.println(1)").prints);
        assert_eq!(reason(Lang::Java, &[], "java.util.System.getenv(1)"), None);
    }

    #[test]
    fn fully_qualified_jvm_effect_classes_are_found() {
        use crate::risks::Risk;

        let cases: &[(&str, Risk, &str)] = &[
            (
                "java.lang.System.getenv(\"HOME\")",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.lang.System.getProperty(\"user.home\")",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.lang.System.lineSeparator()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.lang.System.getProperties()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.lang.Runtime.getRuntime()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.lang.ProcessHandle.current()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.net.InetAddress.getLocalHost()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.nio.charset.Charset.defaultCharset()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.time.ZoneId.systemDefault()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.util.Locale.getDefault()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.util.TimeZone.getDefault()",
                Risk::SharedState,
                "reads the environment",
            ),
            (
                "java.lang.System.currentTimeMillis()",
                Risk::ClockAndRandom,
                "clock or randomness",
            ),
            (
                "java.lang.System.nanoTime()",
                Risk::ClockAndRandom,
                "clock or randomness",
            ),
            (
                "java.lang.Math.random()",
                Risk::ClockAndRandom,
                "clock or randomness",
            ),
            (
                "java.time.Clock.systemUTC()",
                Risk::ClockAndRandom,
                "clock or randomness",
            ),
            (
                "java.util.UUID.randomUUID()",
                Risk::ClockAndRandom,
                "clock or randomness",
            ),
            (
                "java.util.Collections.shuffle(xs)",
                Risk::ClockAndRandom,
                "clock or randomness",
            ),
        ];
        for lang in [Lang::Java, Lang::Kotlin] {
            for &(code, risk, reason_text) in cases {
                let why = reason(lang, &[], code);
                assert!(
                    why.as_deref().is_some_and(|w| w.contains(reason_text)),
                    "{lang:?} {code}: {why:?}"
                );
                let mut facts = crate::ts::scan::FileFacts::default();
                scan_risks(lang, code, &mut facts);
                assert_eq!(facts.risks.get(&risk), Some(&vec![1]), "{lang:?} {code}");
            }

            assert!(reason(lang, &[], "java.lang.System.err.println(1)").is_some());
            assert!(observed(lang, &[], "java.lang.System.out.println(1)").prints);
            for code in [
                "com.acme.System.getenv(\"HOME\")",
                "my.java.lang.System.getenv(\"HOME\")",
            ] {
                assert_eq!(reason(lang, &[], code), None, "{lang:?} {code}");
                let mut facts = crate::ts::scan::FileFacts::default();
                scan_risks(lang, code, &mut facts);
                assert!(facts.risks.is_empty(), "{lang:?} {code}");
            }
        }

        let code = "kotlin.random.Random.nextInt(6)";
        let why = reason(Lang::Kotlin, &[], code);
        assert!(
            why.as_deref()
                .is_some_and(|w| w.contains("clock or randomness")),
            "Kotlin {code}: {why:?}"
        );
        let mut facts = crate::ts::scan::FileFacts::default();
        scan_risks(Lang::Kotlin, code, &mut facts);
        assert_eq!(
            facts.risks.get(&Risk::ClockAndRandom),
            Some(&vec![1]),
            "Kotlin {code}"
        );
    }

    #[test]
    fn kotlin_range_bounds_preserve_randomness_and_class_lines() {
        use crate::risks::Risk;

        for (bound, line) in [
            ("0 ..\n    kotlin.random.Random.nextInt(6)", 2),
            ("0..kotlin.random.Random.nextInt(6)", 1),
            ("0..<kotlin.random.Random.nextInt(6)", 1),
            ("0..Random.nextInt(6)", 1),
            ("0..kotlin.random.Random(42).nextInt(6)", 1),
            (
                "0 ..<\n kotlin\n .random. /* note */\n Random.nextInt(6)",
                4,
            ),
            ("0..kotlin\r\n.random.\n\n Random.nextInt(6)", 4),
        ] {
            let code = format!("fun roll(): IntRange = {bound}");
            assert!(
                reason(Lang::Kotlin, &[], &code)
                    .is_some_and(|why| why.contains("clock or randomness")),
                "{code}"
            );
            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(Lang::Kotlin, &code, &mut facts);
            assert_eq!(
                facts.risks.get(&Risk::ClockAndRandom),
                Some(&vec![line]),
                "{code}"
            );
        }
    }

    #[test]
    fn multiline_jvm_randomness_preserves_package_boundaries_and_source_lines() {
        use crate::risks::Risk;

        for (lang, code, line) in [
            (
                Lang::Java,
                "return new java\n    .util.Random().nextInt(6);",
                2,
            ),
            (
                Lang::Java,
                "new java.\n  security /* note */ .\nSecureRandom()",
                3,
            ),
            (
                Lang::Kotlin,
                "java\r\n.util.\nconcurrent\n .ThreadLocalRandom\n .current()",
                4,
            ),
            (Lang::Kotlin, "kotlin\n  .random.\n Random(42)", 3),
            (Lang::Java, "java.time.\nClock.systemUTC()", 2),
        ] {
            assert!(
                reason(lang, &[], code).is_some_and(|why| why.contains("clock or randomness")),
                "{lang:?} {code}"
            );
            let source = format!("\n{code}\n\njava.lang.System.nanoTime()");
            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(lang, &source, &mut facts);
            assert_eq!(
                facts.risks.get(&Risk::ClockAndRandom),
                Some(&vec![line + 1, source.lines().count() as u32]),
                "{lang:?} {code}"
            );
        }
    }

    #[test]
    fn project_packages_named_like_jdk_helpers_are_not_randomness() {
        use crate::risks::Risk;

        for (lang, code) in [
            (Lang::Java, "com.acme.Collections.shuffle(xs)"),
            (Lang::Java, "concurrent.ThreadLocalRandom.current()"),
            (Lang::Kotlin, "util.Collections.shuffle(xs)"),
            (Lang::Java, "new com.acme.Random()"),
            (Lang::Java, "com.acme.ThreadLocalRandom.next()"),
            (Lang::Java, "new com.acme.SecureRandom()"),
            (Lang::Java, "new com.acme.java.util.Random()"),
            (Lang::Java, "new com.acme. java.util .Random()"),
            (Lang::Java, "new com.acme.\n java.util.Random()"),
            (
                Lang::Java,
                "new com.acme\n .java.security.\n SecureRandom()",
            ),
            (Lang::Java, "com.acme . /* note */ Collections.shuffle(xs)"),
            (Lang::Kotlin, "com.acme. ThreadLocalRandom.current()"),
            (Lang::Kotlin, "com.acme.\n ThreadLocalRandom.current()"),
            (Lang::Kotlin, "com.acme.\n kotlin.random.Random(42)"),
            (Lang::Kotlin, "com.acme.kotlin.random.Random(42)"),
            (
                Lang::Kotlin,
                "0..com.acme.\n kotlin.random.Random.nextInt(6)",
            ),
            (Lang::Kotlin, "0..<com.acme.Random.nextInt(6)"),
            (Lang::Kotlin, "com.acme.java.util.Random()"),
        ] {
            assert_eq!(reason(lang, &[], code), None, "{lang:?}: {code}");
            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(lang, code, &mut facts);
            assert!(facts.risks.is_empty(), "{lang:?} {code}: {:?}", facts.risks);
        }

        for (lang, code) in [
            (Lang::Java, "ThreadLocalRandom.current()"),
            (Lang::Kotlin, "Collections.shuffle(xs)"),
            (Lang::Java, "java.util.Collections.shuffle(xs)"),
            (Lang::Java, "new java.util.Random()"),
            (
                Lang::Java,
                "java.util.concurrent.ThreadLocalRandom.current()",
            ),
            (Lang::Java, "new java.security.SecureRandom()"),
            (Lang::Java, "new java.util .Random().nextInt(6)"),
            (Lang::Java, "java.util .Collections.shuffle(xs)"),
            (
                Lang::Java,
                "java.util.concurrent .ThreadLocalRandom.current()",
            ),
            (Lang::Java, "new java.security .SecureRandom()"),
            (Lang::Kotlin, "kotlin /* note */ .random. Random(42)"),
            (Lang::Kotlin, "kotlin.random.Random(42)"),
            (Lang::Kotlin, "java.util.Random()"),
            (
                Lang::Kotlin,
                "java.util.concurrent.ThreadLocalRandom.current()",
            ),
            (Lang::Kotlin, "java.security.SecureRandom()"),
        ] {
            let why = reason(lang, &[], code);
            assert!(
                why.as_deref()
                    .is_some_and(|w| w.contains("clock or randomness")),
                "{lang:?} {code}: {why:?}"
            );
            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(lang, code, &mut facts);
            assert!(
                facts.risks.contains_key(&Risk::ClockAndRandom),
                "{lang:?} {code}: {:?}",
                facts.risks
            );
        }
    }

    #[test]
    fn library_class_names_do_not_count_as_mutated_parameters() {
        for (lang, class, call) in [
            (Lang::Java, "Arrays", "java.util.Arrays.sort"),
            (Lang::Csharp, "Array", "System.Array.Sort"),
        ] {
            let other = format!("{call}(new int[]{{2,1}}); return {class}.length;");
            assert_eq!(reason(lang, &[class], &other), None, "{lang:?}");
            let direct = format!("{call}({class});");
            let why = reason(lang, &[class], &direct);
            assert!(
                why.as_deref()
                    .is_some_and(|r| r.contains("mutates its argument")),
                "{lang:?}: {why:?}"
            );
        }
    }

    #[test]
    fn java_and_kotlin_clock_system_reads_flag_analyze_and_bridge() {
        for (lang, code) in [
            (Lang::Java, "Clock.systemUTC()"),
            (Lang::Java, "Clock.systemDefaultZone()"),
            (Lang::Java, "Clock.system(zone)"),
            (Lang::Java, "java.time.Clock.systemUTC()"),
            (Lang::Kotlin, "Clock.systemUTC()"),
            (Lang::Kotlin, "Clock.systemDefaultZone()"),
            (Lang::Kotlin, "Clock.system(zone)"),
            (Lang::Kotlin, "java.time.Clock.systemDefaultZone()"),
        ] {
            let fn_src = match lang {
                Lang::Java => format!("public static Object f() {{ return {code}; }}"),
                Lang::Kotlin => format!("fun f() = {code}"),
                _ => unreachable!(),
            };
            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(lang, &fn_src, &mut facts);
            assert!(
                facts
                    .risks
                    .contains_key(&crate::risks::Risk::ClockAndRandom),
                "{lang:?} {code}: {:?}",
                facts.risks
            );
            let why = reason(lang, &[], &fn_src);
            assert!(
                why.as_deref()
                    .is_some_and(|w| w.contains("clock or randomness")),
                "{lang:?} {code}: {why:?}"
            );
        }
        let mut clean = crate::ts::scan::FileFacts::default();
        scan_risks(
            Lang::Java,
            "MyClock.systemUTC(); helper.Clock.systemDefaultZone();",
            &mut clean,
        );
        assert!(clean.risks.is_empty(), "{:?}", clean.risks);
    }

    #[test]
    fn module_qualified_python_datetime_clock_calls_keep_function() {
        for call in [
            "datetime.datetime.now()",
            "datetime.datetime.utcnow()",
            "datetime.datetime.today()",
            "datetime.date.today()",
        ] {
            let code = format!("import datetime\ndef f():\n    return {call}");
            let why = reason(Lang::Python, &[], &code);
            assert!(
                why.as_deref()
                    .is_some_and(|w| w.contains("clock or randomness")),
                "{call}: {why:?}"
            );
        }
        assert_eq!(
            reason(
                Lang::Python,
                &[],
                "def f(helper):\n    return helper.datetime.datetime.now() + helper.datetime.date.today()"
            ),
            None
        );
    }

    #[test]
    fn logging_calls_are_ported_with_a_warning() {
        let logs = vec![LOGS_THROUGH_LOGGING.to_string()];
        for code in [
            "def parse_config(text):\n    logging.info('parsing %s', text)\n    return text\n",
            "def f(x):\n    logging.debug('x')\n    logging.exception('y')\n    return x\n",
            "def f(x):\n    logging.log(logging.INFO, 'x')\n    return x\n",
            "def f(x):\n    logging.getLogger(__name__).warning('x')\n    return x\n",
            "def f(x):\n    log = logging.getLogger(__name__)\n    log.error('x')\n    return x\n",
            "def f(x):\n    lg: logging.Logger = getLogger('a')\n    lg.critical('x')\n    return x\n",
        ] {
            assert_eq!(function_reason(Lang::Python, &["x"], code), None, "{code}");
            assert_eq!(
                port_warnings(Lang::Python, code, &[], &HashMap::new()),
                logs,
                "{code}"
            );
        }
    }

    fn imports(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(local, full)| (local.to_string(), full.to_string()))
            .collect()
    }

    #[test]
    fn imported_logging_names_are_logging_calls() {
        let logs = [LOGS_THROUGH_LOGGING];
        for (code, aliases) in [
            ("lg.warning('x')", imports(&[("lg", "logging")])),
            (
                "lg.getLogger(__name__).info('x')",
                imports(&[("lg", "logging")]),
            ),
            (
                "log = lg.getLogger(__name__)\n    log.error('x')",
                imports(&[("lg", "logging")]),
            ),
            ("warning('x')", imports(&[("warning", "logging.warning")])),
            ("w('x')", imports(&[("w", "logging.info")])),
            (
                "gl(__name__).debug('x')",
                imports(&[("gl", "logging.getLogger")]),
            ),
        ] {
            let code = format!("def f(x):\n    {code}\n    return x\n");
            assert_eq!(function_reason(Lang::Python, &["x"], &code), None, "{code}");
            assert_eq!(
                port_warnings(Lang::Python, &code, &[], &aliases),
                logs,
                "{code}"
            );
        }
    }

    #[test]
    fn imported_warnings_names_are_warnings_calls() {
        for (call, aliases) in [
            ("w.warn('old')", imports(&[("w", "warnings")])),
            (
                "w.warn_explicit('old', X, 'f', 1)",
                imports(&[("w", "warnings")]),
            ),
            ("warn('old')", imports(&[("warn", "warnings.warn")])),
            ("emit('old')", imports(&[("emit", "warnings.warn")])),
        ] {
            let code = format!("def f(x):\n    {call}\n    return x\n");
            assert_eq!(function_reason(Lang::Python, &["x"], &code), None, "{code}");
            assert_eq!(
                port_warnings(Lang::Python, &code, &[], &aliases),
                [PYTHON_WARNS],
                "{code}"
            );
        }
    }

    #[test]
    fn a_name_that_is_not_the_logging_import_is_not_a_logging_call() {
        let logging = imports(&[
            ("lg", "logging"),
            ("info", "logging.info"),
            ("w", "warnings"),
        ]);
        for code in [
            "def f(x):\n    other.warning('x')\n    return x\n",
            "def f(x):\n    warn('x')\n    return x\n",
            "def f(x):\n    self.lg.warning('x')\n    return x\n",
            "def f(x):\n    self.info('x')\n    return x\n",
            "def f(x):\n    my_info('x')\n    return x\n",
            "def f(x):\n    w.catch_warnings()\n    return x\n",
            "def f(x):\n    # lg.warning('x')\n    return x\n",
            "def f(x):\n    return 'info(x) w.warn(x)'\n",
        ] {
            assert!(
                port_warnings(Lang::Python, code, &[], &logging).is_empty(),
                "{code}"
            );
        }
        let code = "def f(x):\n    lg.warning('x')\n    info('x')\n    w.warn('x')\n    return x\n";
        assert!(port_warnings(Lang::Python, code, &[], &HashMap::new()).is_empty());
    }

    #[test]
    fn a_logger_made_through_an_imported_name_is_a_module_logger() {
        let aliases = imports(&[("lg", "logging"), ("gl", "logging.getLogger")]);
        let sorted = |code: &str, aliases| {
            let mut names = python_logger_names(code, aliases);
            names.sort();
            names
        };
        assert_eq!(
            sorted(
                "a = lg.getLogger(__name__)\nb: Logger = gl('b')\nc = other.getLogger('c')\n",
                &aliases
            ),
            ["a", "b"]
        );
        assert_eq!(
            sorted(
                "a = lg.getLogger('a')\nb = getLogger('b')\n",
                &HashMap::new()
            ),
            ["b"]
        );
    }

    #[test]
    fn a_module_logger_is_a_logging_call() {
        let code = "def via_logger(n):\n    logger.debug('n=%d', n)\n    return n * 2\n";
        assert_eq!(function_reason(Lang::Python, &["n"], code), None);
        assert_eq!(
            port_warnings(Lang::Python, code, &["logger".to_string()], &HashMap::new()),
            [LOGS_THROUGH_LOGGING]
        );
        assert!(port_warnings(Lang::Python, code, &[], &HashMap::new()).is_empty());
        assert!(
            port_warnings(Lang::Python, code, &["log".to_string()], &HashMap::new()).is_empty()
        );
    }

    #[test]
    fn logger_names_come_from_get_logger_assignments() {
        assert_eq!(
            python_logger_names(
                "logger = logging.getLogger(__name__)\n_log: Logger = getLogger('x')\n\
                 self.audit = logging.getLogger('a')\nif x == logging.getLogger('b'): pass\n\
                 # mine = logging.getLogger('c')\n",
                &HashMap::new()
            ),
            ["logger", "_log"]
        );
    }

    #[test]
    fn mentions_of_logging_are_not_calls() {
        for code in [
            "def f(x):\n    # logging.info('x')\n    return x\n",
            "def f(x):\n    return 'logging.info(x)'\n",
            "def f(x):\n    return self.logging.info(x)\n",
            "def f(x):\n    return logging.INFO\n",
            "def f(x):\n    return my_logging.info(x)\n",
        ] {
            assert!(
                port_warnings(Lang::Python, code, &[], &HashMap::new()).is_empty(),
                "{code}"
            );
        }
    }

    #[test]
    fn warnings_warn_is_ported_with_a_stronger_warning() {
        let code =
            "def deprecated(n):\n    warnings.warn('old', DeprecationWarning)\n    return n\n";
        assert_eq!(function_reason(Lang::Python, &["n"], code), None);
        let found = port_warnings(Lang::Python, code, &[], &HashMap::new());
        assert_eq!(found, [PYTHON_WARNS]);
        assert!(found[0].contains("-W error") && found[0].contains("exception"));
        let both = "def f(n):\n    warnings.warn('old')\n    logging.info('n')\n    return n\n";
        assert_eq!(
            port_warnings(Lang::Python, both, &[], &HashMap::new()),
            [PYTHON_WARNS, LOGS_THROUGH_LOGGING]
        );
    }

    #[test]
    fn process_emit_warning_is_ported_with_a_warning() {
        let code = "function old(a: number): number {\n  process.emitWarning('old', 'DeprecationWarning');\n  return a;\n}";
        assert_eq!(function_reason(Lang::Ts, &["a"], code), None);
        let found = port_warnings(Lang::Ts, code, &[], &HashMap::new());
        assert_eq!(found, [NODE_EMITS_WARNING]);
        assert!(found[0].contains("--throw-deprecation"));
        assert!(
            port_warnings(
                Lang::Ts,
                "function f() { return x.process.emitWarning('a') }",
                &[],
                &HashMap::new()
            )
            .is_empty()
        );
        assert!(
            port_warnings(
                Lang::Python,
                "def f():\n    process.emitWarning('a')\n",
                &[],
                &HashMap::new()
            )
            .is_empty()
        );
    }

    #[test]
    fn imported_process_names_are_emit_warning_calls() {
        let imports = imports(&[("emitWarning", "process.emitWarning"), ("proc", "process")]);
        for call in [
            "emitWarning('old')",
            "proc.emitWarning('old')",
            "process.emitWarning('old')",
        ] {
            let code = format!("function f(a: number): number {{\n  {call};\n  return a;\n}}");
            assert_eq!(function_reason(Lang::Ts, &["a"], &code), None, "{code}");
            assert_eq!(
                port_warnings(Lang::Ts, &code, &[], &imports),
                [NODE_EMITS_WARNING],
                "{code}"
            );
        }
        for code in [
            "function f() { x.emitWarning('a') }",
            "function f() { return myemitWarning('a') }",
            "function f() { return other.emitWarning('a') }",
            "function f() { // proc.emitWarning('a')\n }",
            "function f() { return 'emitWarning(a)' }",
            "function f() { return proc.emitWarningX('a') }",
        ] {
            assert!(
                port_warnings(Lang::Ts, code, &[], &imports).is_empty(),
                "{code}"
            );
        }
        let code = "function f() { emitWarning('a'); proc.emitWarning('a') }";
        assert!(port_warnings(Lang::Ts, code, &[], &HashMap::new()).is_empty());
    }

    #[test]
    fn logging_does_not_hide_a_real_effect() {
        for (code, effect) in [
            (
                "def f(x):\n    logging.info('x')\n    sys.stderr.write(x)\n    return x\n",
                "prints (`sys.stderr.write`)",
            ),
            (
                "def f(x):\n    logger.info('x')\n    print(x, file=sys.stderr)\n    return x\n",
                "prints (`print`)",
            ),
            (
                "def f(x):\n    logger.info('x')\n    return os.environ['HOME'] + x\n",
                "reads the environment (`os.environ`)",
            ),
            (
                "def f(x):\n    global seen\n    warnings.warn('x')\n    return x\n",
                "uses state outside its arguments (`global`)",
            ),
        ] {
            let why = function_reason(Lang::Python, &["x"], code);
            assert!(
                why.as_deref().is_some_and(|w| w.starts_with(effect)),
                "{code}: {why:?}"
            );
        }
        let ts = "function f(x: string): string {\n  process.emitWarning('x');\n  console.error(x);\n  return x;\n}";
        assert!(
            function_reason(Lang::Ts, &["x"], ts)
                .as_deref()
                .is_some_and(|w| w.starts_with("prints (`console.error`)"))
        );
        let env = "function f(x: string): string {\n  process.emitWarning('x');\n  return process.env.HOME + x;\n}";
        assert!(
            function_reason(Lang::Ts, &["x"], env)
                .as_deref()
                .is_some_and(|w| w.starts_with("reads the environment"))
        );
    }

    #[test]
    fn an_imported_name_reads_the_same_effect_as_its_qualified_call() {
        let java_env = "import static java.lang.System.getenv;\nclass S { static String e() { return getenv(\"HOME\"); } }";
        let e = "static String e() { return getenv(\"HOME\"); }";
        assert!(
            reason_with_imports(Lang::Java, &[], e, java_env)
                .as_deref()
                .is_some_and(|w| w.starts_with("reads the environment")),
            "{:?}",
            reason_with_imports(Lang::Java, &[], e, java_env)
        );
        let java_clock = "import static java.time.Instant.now;\nclass S { static long c() { return now().toEpochMilli(); } }";
        let c = "static long c() { return now().toEpochMilli(); }";
        assert!(
            reason_with_imports(Lang::Java, &[], c, java_clock)
                .as_deref()
                .is_some_and(|w| w.contains("clock or randomness")),
            "{:?}",
            reason_with_imports(Lang::Java, &[], c, java_clock)
        );
        let kotlin =
            "import kotlin.random.Random as R\nobject Bits { fun r1(): Int = R.nextInt(10) }";
        let r = "fun r1(): Int = R.nextInt(10)";
        assert!(
            reason_with_imports(Lang::Kotlin, &[], r, kotlin)
                .as_deref()
                .is_some_and(|w| w.contains("clock or randomness")),
            "{:?}",
            reason_with_imports(Lang::Kotlin, &[], r, kotlin)
        );
        let py = "from os import environ as E\nimport os as o\ndef env2(): return E.get(\"HOME\")\ndef env3(): return o.getenv(\"HOME\")";
        for code in [
            "def env2(): return E.get(\"HOME\")",
            "def env3(): return o.getenv(\"HOME\")",
        ] {
            assert!(
                reason_with_imports(Lang::Python, &[], code, py)
                    .as_deref()
                    .is_some_and(|w| w.starts_with("reads the environment")),
                "{code}: {:?}",
                reason_with_imports(Lang::Python, &[], code, py)
            );
        }
        assert_eq!(
            reason_with_imports(Lang::Python, &[], "def env2(): return E.get(\"HOME\")", ""),
            None
        );
    }

    #[test]
    fn ruby_globals_and_captured_output_are_distinct() {
        use crate::risks::Risk;
        let source = "def self.count; $counter; end\ndef own; @count; end\ndef self.say(x); $stdout.puts(x); x; end";
        let mut facts = crate::ts::scan::FileFacts::default();
        scan_risks(Lang::Ruby, source, &mut facts);
        assert_eq!(facts.risks.get(&Risk::SharedState), Some(&vec![1]));
        for literal in ["/x$/", "%r{x$}"] {
            let body = format!("def self.label(x); x =~ {literal} ? 1 : 0; end");
            assert_eq!(function_reason(Lang::Ruby, &["x"], &body), None);
            let mut facts = crate::ts::scan::FileFacts::default();
            scan_risks(Lang::Ruby, &body, &mut facts);
            assert!(!facts.risks.contains_key(&Risk::SharedState));
        }
        for code in [
            "$stdout.puts(x)",
            "$stdout.print x",
            "$stdout << x",
            "$stdout.write(x)",
            "$stdout. puts(x)",
            "[$stdout.puts, x]",
            "[x, $stdout.puts]",
            "$stdout . print x",
            "$stdout.\tprintf(x)",
            "$stdout. write(x)",
            "$stdout. putc(x)",
        ] {
            assert_eq!(function_reason(Lang::Ruby, &["x"], code), None, "{code}");
            assert!(observed(Lang::Ruby, &["x"], code).prints, "{code}");
        }
        for code in [
            "$stdout = x",
            "$stdout",
            "$stdout_orig.puts(x)",
            "$stdout. puts_more(x)",
            "[$stdout, x]",
            "[$stdout.puts_more, x]",
            "$stdout. read(x)",
            "$stderr.puts(x)",
            "$stdout.puts(x); $counter",
        ] {
            assert!(
                function_reason(Lang::Ruby, &["x"], code).is_some(),
                "{code}"
            );
        }
    }

    #[test]
    fn python_imports_are_parsed_once_and_do_not_rewrite_each_other() {
        let code = "def f(): return os.getenv('HOME')";
        assert!(reason_with_imports(Lang::Python, &[], code, "import os.path").is_some());
        let fake = "\"\"\"\nfrom os import environ as E\n\"\"\"";
        let dictionary = "def f():\n    E = {'key': 1}\n    return E.get('key', 0)";
        assert_eq!(
            reason_with_imports(Lang::Python, &[], dictionary, fake),
            None
        );
        let real = "from os import (environ as E,)";
        assert!(reason_with_imports(Lang::Python, &[], "E.get ('x')", real).is_some());
        assert_eq!(
            reason_with_imports(Lang::Python, &["E"], "E.get('x')", real),
            None
        );
        for imports in [
            "import time as t\nimport math as time",
            "import math as time\nimport time as t",
        ] {
            assert_eq!(
                expand_imports(Lang::Python, imports, "t.time() + time.ceil(x)", &[]),
                "time.time() + math.ceil(x)"
            );
            assert!(reason_with_imports(Lang::Python, &[], "t.time()", imports).is_some());
        }
    }

    #[test]
    fn a_parameter_named_process_is_caller_data() {
        let code = "export const label = (process: {argv0: string}) => process.argv0";
        assert_eq!(function_reason(Lang::Ts, &["process"], code), None);
        assert!(function_reason(Lang::Ts, &["other"], "return process.argv0").is_some());
        assert!(function_reason(Lang::Ts, &["process"], "return os.hostname()").is_some());
    }

    #[test]
    fn go_raw_string_ending_with_backslash_does_not_swallow_following_effects() {
        let code = "func f(s string) string {\n\tif strings.HasSuffix(s, `\\`) {\n\t\treturn os.Getenv(\"HOME\")\n\t}\n\treturn s\n}";
        assert!(
            function_reason(Lang::Go, &["s"], code).is_some(),
            "os.Getenv after Go raw string ending with backslash must be detected"
        );
    }

    #[test]
    fn csharp_verbatim_strings_handle_trailing_backslash_multiline_and_doubled_quotes() {
        let trailing_bs =
            r#"string F() { var p = @"C:\"; return Environment.GetEnvironmentVariable("HOME"); }"#;
        assert!(
            function_reason(Lang::Csharp, &[], trailing_bs).is_some(),
            "Environment.GetEnvironmentVariable after @\"C:\\\" must be detected"
        );

        let multiline = r#"string F() {
    var s = @"line1
Environment.GetEnvironmentVariable(""HOME"")
line3";
    return s;
}"#;
        assert_eq!(
            function_reason(Lang::Csharp, &[], multiline),
            None,
            "effect mention inside multiline C# verbatim string must be blanked"
        );

        let doubled_quotes = r#"string F() {
    var s = @"say ""Environment.GetEnvironmentVariable(""HOME"")"" ok";
    return s;
}"#;
        assert_eq!(blank(Lang::Csharp, r#"@"a ""b"" c""#), r#"@"         ""#);
        assert_eq!(
            function_reason(Lang::Csharp, &[], doubled_quotes),
            None,
            "doubled quotes inside C# verbatim string must not close it early"
        );

        let interpolated = r#"string F() { var p = @$"C:\{Environment.GetEnvironmentVariable("HOME")}\"; return p; }"#;
        assert!(
            function_reason(Lang::Csharp, &[], interpolated).is_some(),
            "interpolation inside @$\"...\" must remain visible"
        );

        let interp_trailing =
            r#"string F() { var p = $@"C:\"; return Environment.GetEnvironmentVariable("HOME"); }"#;
        assert!(
            function_reason(Lang::Csharp, &[], interp_trailing).is_some(),
            "effect after $@\"C:\\\" must be detected"
        );
    }
}
