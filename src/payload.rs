use crate::cli::{Security, Vcard, Wifi};

const MAX_SSID_BYTES: usize = 32;

pub fn wifi(args: &Wifi, password: Option<&str>) -> Result<String, String> {
    require_text("the network name", &args.ssid)?;
    if args.ssid.len() > MAX_SSID_BYTES {
        return Err(format!(
            "the network name is longer than {MAX_SSID_BYTES} bytes"
        ));
    }
    let security = match args.security {
        Security::Wpa => "WPA",
        Security::Wep => "WEP",
        Security::Nopass => "nopass",
    };
    let mut out = format!("WIFI:T:{security};S:{};", escape(&args.ssid, "\\;,\":"));
    match (args.security, password) {
        (Security::Nopass, None) => {}
        (Security::Nopass, Some(_)) => {
            return Err("--security nopass takes no password".into());
        }
        (_, None) => {
            return Err(
                "a password is required: set QRSMITH_WIFI_PASSWORD, use --password-stdin, \
                 or pass --security nopass"
                    .into(),
            );
        }
        (_, Some(password)) => {
            require_text("the password", password)?;
            out.push_str(&format!("P:{};", escape(password, "\\;,\":")));
        }
    }
    if args.hidden {
        out.push_str("H:true;");
    }
    out.push(';');
    Ok(out)
}

pub fn vcard(args: &Vcard) -> Result<String, String> {
    let first = args.first_name.as_deref().unwrap_or_default();
    let last = args.last_name.as_deref().unwrap_or_default();
    let full = [first, last]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    require_text("the name", &full)?;

    let text = |value: &str| escape(value, "\\;,");
    let mut lines = vec![
        "BEGIN:VCARD".to_string(),
        "VERSION:3.0".to_string(),
        format!("N:{};{};;;", text(last), text(first)),
        format!("FN:{}", text(&full)),
    ];
    let fields = [
        ("ORG", &args.org, true),
        ("TITLE", &args.title, true),
        ("TEL", &args.phone, true),
        ("EMAIL", &args.email, true),
        ("URL", &args.url, false),
    ];
    for (key, value, is_text) in fields {
        let Some(value) = value else { continue };
        require_text(key, value)?;
        let value = if is_text { text(value) } else { value.clone() };
        lines.push(format!("{key}:{value}"));
    }
    lines.push("END:VCARD".to_string());
    Ok(lines.join("\r\n"))
}

fn require_text(what: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{what} is empty"));
    }
    if value.chars().any(char::is_control) {
        return Err(format!("{what} contains control characters"));
    }
    Ok(())
}

fn escape(value: &str, special: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        if special.contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}
