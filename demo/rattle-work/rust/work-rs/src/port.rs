// Generated from the `.rt` file beside it: edit that one. abdbfdaf

pub fn distance(a: String, b: String) -> Result<f64, String> {
    let a: Vec<u16> = a.encode_utf16().collect();
    let b: Vec<u16> = b.encode_utf16().collect();
    let mut row: Vec<u32> = (0..=b.len() as u32).collect();
    let mut next = row.clone();
    for (i, x) in a.iter().enumerate() {
        next[0] = i as u32 + 1;
        for (j, y) in b.iter().enumerate() {
            let swap = row[j] + u32::from(x != y);
            next[j + 1] = swap.min(row[j + 1] + 1).min(next[j] + 1);
        }
        std::mem::swap(&mut row, &mut next);
    }
    Ok(f64::from(row[b.len()]))
}

pub fn primes(limit: f64) -> Result<f64, String> {
    let size = limit + 1.0;
    if !(0.0..=4294967295.0).contains(&size) || size.fract() != 0.0 {
        return Err("RangeError: Invalid array length".to_string());
    }
    let limit = limit as usize;
    let mut composite = vec![false; limit + 1];
    let mut count = 0u32;
    for n in 2..=limit {
        if composite[n] {
            continue;
        }
        count += 1;
        let mut m = n * n;
        while m <= limit {
            composite[m] = true;
            m += n;
        }
    }
    Ok(f64::from(count))
}
