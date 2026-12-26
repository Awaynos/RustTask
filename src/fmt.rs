pub fn fmt_dec(v: f64, digits: usize) -> String {
    format!("{:.*}", digits, v).replace('.', ",")
}

pub fn fmt_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

pub fn fmt_bytes(b: u64) -> String {
    let mib = b as f64 / 1_048_576.0;
    if mib >= 10_240.0 {
        format!("{} ГБ", fmt_dec(b as f64 / 1_073_741_824.0, 2))
    } else if mib >= 1.0 {
        format!("{} МБ", fmt_dec(mib, 1))
    } else {
        format!("{} КБ", fmt_dec(b as f64 / 1024.0, 0))
    }
}

pub fn fmt_gb(b: u64) -> String {
    format!("{} ГБ", fmt_dec(b as f64 / 1_073_741_824.0, 1))
}

pub fn fmt_gb_value(b: u64) -> f64 {
    b as f64 / 1_073_741_824.0
}

pub fn fmt_rate_disk(bps: u64) -> String {
    let mib = bps as f64 / 1_048_576.0;
    if mib < 0.05 {
        "0 МБ/с".into()
    } else if mib < 10.0 {
        format!("{} МБ/с", fmt_dec(mib, 1))
    } else if mib < 1024.0 {
        format!("{} МБ/с", fmt_dec(mib, 0))
    } else {
        format!("{} ГБ/с", fmt_dec(mib / 1024.0, 2))
    }
}

pub fn fmt_rate_net(bps_bytes: f64) -> String {
    let mbit = bps_bytes * 8.0 / 1_000_000.0;
    if mbit < 0.05 {
        "0 Мбит/с".into()
    } else if mbit < 10.0 {
        format!("{} Мбит/с", fmt_dec(mbit, 1))
    } else if mbit < 1000.0 {
        format!("{} Мбит/с", fmt_dec(mbit, 0))
    } else {
        format!("{} Гбит/с", fmt_dec(mbit / 1000.0, 2))
    }
}

pub fn fmt_pct(p: f32) -> String {
    format!("{} %", p.max(0.0).round() as i64)
}

pub fn fmt_pct1(p: f32) -> String {
    format!("{} %", fmt_dec(p.max(0.0) as f64, 1))
}

pub fn fmt_mhz(mhz: u64) -> String {
    if mhz >= 1000 {
        format!("{} ГГц", fmt_dec(mhz as f64 / 1000.0, 2))
    } else {
        format!("{} МГц", mhz)
    }
}

pub fn fmt_uptime(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{}:{:02}:{:02}:{:02}", d, h, m, s)
}

pub fn fmt_hms_ms(ms: u64) -> String {
    let total = ms / 1000;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{}:{:02}", m, s)
    }
}

pub fn plural_ru(n: usize, one: &str, few: &str, many: &str) -> String {
    let n100 = n % 100;
    let n10 = n % 10;
    let word = if (11..=14).contains(&n100) {
        many
    } else if n10 == 1 {
        one
    } else if (2..=4).contains(&n10) {
        few
    } else {
        many
    };
    format!("{} {}", n, word)
}
