use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct Flags {
    values: BTreeMap<String, String>,
    switches: Vec<String>,
}

impl Flags {
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }

    pub fn has(&self, name: &str) -> bool {
        self.switches.iter().any(|s| s == name)
    }
}

pub fn parse(args: &[String], with_value: &[&str], switches: &[&str]) -> Result<Flags, String> {
    let mut flags = Flags::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(name) = arg.strip_prefix("--") else {
            return Err(format!("unexpected argument \"{arg}\""));
        };
        if with_value.contains(&name) {
            let value = iter
                .next()
                .ok_or_else(|| format!("--{name} needs a value"))?;
            if flags
                .values
                .insert(name.to_owned(), value.clone())
                .is_some()
            {
                return Err(format!("--{name} given more than once"));
            }
        } else if switches.contains(&name) {
            if flags.has(name) {
                return Err(format!("--{name} given more than once"));
            }
            flags.switches.push(name.to_owned());
        } else {
            return Err(format!("unknown option --{name}"));
        }
    }
    Ok(flags)
}
