//! Generates `docs/messages.md` and `athena.dbc` from the signal
//! descriptions, and checks the committed copies are up to date.
//!
//! Regenerate both with `UPDATE_GENERATED=1 cargo test`.

use std::fmt::Write;

use crate::{MESSAGES, MessageDef, Mux, Node, Period, Signal};

/// Print a number without float noise: at most 6 decimals, trailing zeros
/// trimmed (`-3276.8`, `0.01`, `1`).
fn num(x: f64) -> String {
    let s = format!("{x:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

fn period(p: Period) -> String {
    match p {
        Period::Every(ms) => format!("every {ms} ms"),
        Period::EveryAndOnChange(ms) => format!("every {ms} ms and on change"),
        Period::OnChange => "on change".into(),
    }
}

fn physical_range(s: &Signal) -> (f64, f64) {
    let (lo, hi) = if s.signed {
        (
            -(2f64.powi(s.len as i32 - 1)),
            2f64.powi(s.len as i32 - 1) - 1.0,
        )
    } else {
        (0.0, 2f64.powi(s.len as i32) - 1.0)
    };
    // The invalid marker isn't a physical value.
    let hi = if s.invalid { hi - 1.0 } else { hi };
    (lo * s.factor + s.offset, hi * s.factor + s.offset)
}

fn multiplexed(m: &MessageDef) -> bool {
    m.signals.iter().any(|s| s.mux == Mux::Multiplexor)
}

// ---- Markdown ----------------------------------------------------------------

pub fn markdown() -> String {
    let mut out = String::new();
    out.push_str(
        "# Athena CAN messages\n\n\
         Generated from the `athena-can` crate. Do not edit by hand: change the signal \
         descriptions in `src/` and run `UPDATE_GENERATED=1 cargo test`.\n\n\
         Classic CAN 2.0B, 11-bit IDs, 500 kbit/s. Little-endian (Intel); start bit 0 is the \
         least significant bit of byte 0. Physical value = raw × scale + offset. \"Invalid\" is \
         the raw value meaning sensor fault or not available. Unlisted bits are reserved: sent \
         as 0, ignored on receipt.\n",
    );
    for m in MESSAGES {
        let _ = write!(
            out,
            "\n## 0x{:03X} {}\n\n{} · {} · DLC {}\n\n",
            m.id,
            m.name,
            m.sender,
            period(m.period),
            m.dlc
        );
        if !m.comment.is_empty() {
            let _ = write!(out, "{}\n\n", m.comment);
        }
        let mux = multiplexed(m);
        out.push_str(if mux {
            "| Mux | Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |\n\
             | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n"
        } else {
            "| Start bit | Length | Signal | Type | Scale | Offset | Unit | Invalid | Values and notes |\n\
             | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n"
        });
        for s in m.signals {
            if mux {
                let cell = match s.mux {
                    Mux::Plain => "all".to_string(),
                    Mux::Multiplexor => "multiplexer".to_string(),
                    Mux::Muxed(v) => v.to_string(),
                };
                let _ = write!(out, "| {cell} ");
            }
            let kind = if s.len == 1 && !s.signed {
                "flag"
            } else if s.signed {
                "signed"
            } else {
                "unsigned"
            };
            let invalid = if s.invalid {
                format!("0x{:X}", s.invalid_raw())
            } else {
                String::new()
            };
            let mut notes: Vec<String> = s.values.iter().map(|(v, l)| format!("{v} {l}")).collect();
            if !s.comment.is_empty() {
                notes.push(s.comment.to_string());
            }
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                s.start,
                s.len,
                s.name,
                kind,
                num(s.factor),
                num(s.offset),
                s.unit,
                invalid,
                notes.join("; ")
            );
        }
    }
    out
}

// ---- DBC -------------------------------------------------------------------

fn dbc_escape(s: &str) -> String {
    s.replace('"', "'")
}

pub fn dbc() -> String {
    let mut out = String::new();
    out.push_str("VERSION \"athena-can\"\n\n");
    out.push_str("NS_ :\n\tCM_\n\tVAL_\n\nBS_:\n\n");
    let nodes: Vec<&str> = Node::ALL.iter().map(|n| n.name()).collect();
    let _ = writeln!(out, "BU_: {}\n", nodes.join(" "));

    for m in MESSAGES {
        let _ = writeln!(out, "BO_ {} {}: {} {}", m.id, m.name, m.dlc, m.sender);
        for s in m.signals {
            let mux = match s.mux {
                Mux::Plain => String::new(),
                Mux::Multiplexor => " M".into(),
                Mux::Muxed(v) => format!(" m{v}"),
            };
            let (lo, hi) = physical_range(s);
            let _ = writeln!(
                out,
                " SG_ {}{} : {}|{}@1{} ({},{}) [{}|{}] \"{}\" Vector__XXX",
                s.name,
                mux,
                s.start,
                s.len,
                if s.signed { '-' } else { '+' },
                num(s.factor),
                num(s.offset),
                num(lo),
                num(hi),
                s.unit
            );
        }
        out.push('\n');
    }

    for m in MESSAGES {
        let mut comment = format!("{}. {}", m.sender, period(m.period));
        if !m.comment.is_empty() {
            let _ = write!(comment, ". {}", m.comment);
        }
        let _ = writeln!(out, "CM_ BO_ {} \"{}\";", m.id, dbc_escape(&comment));
        for s in m.signals {
            let mut notes = Vec::new();
            if s.invalid {
                notes.push(format!("Invalid = raw 0x{:X}.", s.invalid_raw()));
            }
            if !s.comment.is_empty() {
                notes.push(s.comment.to_string());
            }
            if !notes.is_empty() {
                let _ = writeln!(
                    out,
                    "CM_ SG_ {} {} \"{}\";",
                    m.id,
                    s.name,
                    dbc_escape(&notes.join(" "))
                );
            }
        }
    }
    out.push('\n');

    for m in MESSAGES {
        for s in m.signals.iter().filter(|s| !s.values.is_empty()) {
            let values: Vec<String> = s
                .values
                .iter()
                .map(|(v, l)| format!("{v} \"{}\"", dbc_escape(l)))
                .collect();
            let _ = writeln!(out, "VAL_ {} {} {} ;", m.id, s.name, values.join(" "));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_or_update(relative: &str, generated: &str) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        if std::env::var_os("UPDATE_GENERATED").is_some() {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).expect("create output directory");
            }
            std::fs::write(&path, generated).expect("write generated file");
            return;
        }
        let committed = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            committed == generated,
            "{relative} is out of date with the signal descriptions; run `UPDATE_GENERATED=1 cargo test`"
        );
    }

    #[test]
    fn markdown_is_up_to_date() {
        check_or_update("docs/messages.md", &markdown());
    }

    #[test]
    fn dbc_is_up_to_date() {
        check_or_update("athena.dbc", &dbc());
    }

    #[test]
    // The literal is the f64 that 16-bit scaling really produces.
    #[allow(clippy::excessive_precision)]
    fn numbers_print_cleanly() {
        assert_eq!(num(-3276.8000000000002), "-3276.8");
        assert_eq!(num(0.01), "0.01");
        assert_eq!(num(1.0), "1");
        assert_eq!(num(-50.0), "-50");
        assert_eq!(num(-0.0), "0");
    }

    #[test]
    fn dbc_has_every_message_and_mux_markers() {
        let d = dbc();
        for m in MESSAGES {
            assert!(
                d.contains(&format!("BO_ {} {}:", m.id, m.name)),
                "{}",
                m.name
            );
        }
        assert!(d.contains(" SG_ Mux M : 0|8@1+"));
        assert!(d.contains(" SG_ Ch27Current m8 : 40|16@1+"));
        assert!(d.contains(" SG_ Boost : 0|16@1- (0.1,0) [-3276.8|3276.6] \"kPa\""));
    }
}
