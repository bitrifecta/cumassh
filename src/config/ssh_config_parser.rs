use crate::config::{
    import_ssh_config::{ImportedProfile, SshConfigImportPreview},
    model::{ForwardRule, Profile, SshOption},
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct HostSection {
    aliases: Vec<String>,
    host_name: Option<String>,
    user: Option<String>,
    port: Option<u16>,
    identity_file: Option<String>,
    proxy_jump: Option<String>,
    forwards: Vec<ForwardRule>,
    warnings: Vec<String>,
}

impl HostSection {
    fn new(aliases: Vec<String>) -> Self {
        Self {
            aliases,
            host_name: None,
            user: None,
            port: None,
            identity_file: None,
            proxy_jump: None,
            forwards: Vec::new(),
            warnings: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.aliases.is_empty()
    }
}

pub(super) fn parse_ssh_config(contents: &str) -> SshConfigImportPreview {
    let mut preview = SshConfigImportPreview::default();
    let mut current = HostSection::default();

    for (line_index, raw_line) in contents.lines().enumerate() {
        let Some((keyword, values)) = parse_line(raw_line) else {
            continue;
        };

        if keyword.eq_ignore_ascii_case("Host") {
            flush_section(&mut preview, std::mem::take(&mut current));
            current = HostSection::new(values);
            continue;
        }

        if current.is_empty() {
            continue;
        }

        apply_directive(&mut current, &keyword, values, line_index + 1);
    }

    flush_section(&mut preview, current);
    preview
}

fn flush_section(preview: &mut SshConfigImportPreview, section: HostSection) {
    if section.is_empty() {
        return;
    }

    let literal_aliases = section
        .aliases
        .iter()
        .filter(|alias| is_literal_host_alias(alias))
        .cloned()
        .collect::<Vec<_>>();

    if literal_aliases.is_empty() {
        preview.push_skip(format!(
            "skipped Host {} because it only contains patterns",
            section.aliases.join(" ")
        ));
        return;
    }

    for alias in literal_aliases {
        let host = section.host_name.clone().unwrap_or_else(|| alias.clone());
        let mut profile = Profile::new(alias.clone(), host);
        profile.username = section.user.clone();
        profile.port = section.port.unwrap_or(22);
        profile.identity_file = section
            .identity_file
            .as_ref()
            .map(|path| std::path::PathBuf::from(expand_home(path)));
        profile.forwards = section.forwards.clone();

        if let Some(proxy_jump) = &section.proxy_jump {
            profile.ssh_options.push(SshOption {
                key: "ProxyJump".to_string(),
                value: Some(proxy_jump.clone()),
            });
        }

        profile.tags.push("imported".to_string());
        profile.tags.push("ssh-config".to_string());

        preview.push_import(ImportedProfile::new(
            profile,
            alias,
            section.warnings.clone(),
        ));
    }
}

fn apply_directive(
    section: &mut HostSection,
    keyword: &str,
    values: Vec<String>,
    line_number: usize,
) {
    match keyword.to_ascii_lowercase().as_str() {
        "hostname" => section.host_name = first_value(values),
        "user" => section.user = first_value(values),
        "port" => match first_value(values).and_then(|value| value.parse::<u16>().ok()) {
            Some(port) if port > 0 => section.port = Some(port),
            _ => section
                .warnings
                .push(format!("line {line_number}: skipped invalid Port")),
        },
        "identityfile" => section.identity_file = first_value(values),
        "proxyjump" => section.proxy_jump = first_value(values),
        "localforward" => match parse_direct_forward(values, ForwardDirection::Local) {
            Some(forward) => section.forwards.push(forward),
            None => section.warnings.push(format!(
                "line {line_number}: skipped unsupported LocalForward"
            )),
        },
        "remoteforward" => match parse_direct_forward(values, ForwardDirection::Remote) {
            Some(forward) => section.forwards.push(forward),
            None => section.warnings.push(format!(
                "line {line_number}: skipped unsupported RemoteForward"
            )),
        },
        "dynamicforward" => match parse_dynamic_forward(values) {
            Some(forward) => section.forwards.push(forward),
            None => section.warnings.push(format!(
                "line {line_number}: skipped unsupported DynamicForward"
            )),
        },
        "proxycommand" => section.warnings.push(format!(
            "line {line_number}: skipped ProxyCommand for safety"
        )),
        _ => {}
    }
}

fn parse_line(raw_line: &str) -> Option<(String, Vec<String>)> {
    let stripped = strip_comment(raw_line).trim().to_string();

    if stripped.is_empty() {
        return None;
    }

    let (keyword, rest) = if let Some((keyword, rest)) = stripped.split_once('=') {
        (keyword.trim().to_string(), rest.trim().to_string())
    } else {
        let mut parts = stripped.splitn(2, char::is_whitespace);
        let keyword = parts.next()?.trim().to_string();
        let rest = parts.next().unwrap_or_default().trim().to_string();
        (keyword, rest)
    };

    (!keyword.is_empty()).then(|| (keyword, split_values(&rest)))
}

fn strip_comment(line: &str) -> String {
    let mut result = String::new();
    let mut in_single = false;
    let mut in_double = false;

    for character in line.chars() {
        match character {
            '\'' if !in_double => {
                in_single = !in_single;
                result.push(character);
            }
            '"' if !in_single => {
                in_double = !in_double;
                result.push(character);
            }
            '#' if !in_single && !in_double => break,
            _ => result.push(character),
        }
    }

    result
}

fn split_values(value: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;

    for character in value.chars() {
        match character {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            character if character.is_whitespace() && !in_single && !in_double => {
                if !current.is_empty() {
                    values.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(character),
        }
    }

    if !current.is_empty() {
        values.push(current);
    }

    values
}

fn parse_direct_forward(values: Vec<String>, direction: ForwardDirection) -> Option<ForwardRule> {
    match values.as_slice() {
        [listen, target] => {
            let (bind_host, bind_port) = parse_bind_endpoint(listen)?;
            let (target_host, target_port) = parse_target_endpoint(target)?;

            Some(direction.rule(bind_host, bind_port, target_host, target_port))
        }
        [combined] => parse_combined_direct_forward(combined, direction),
        _ => None,
    }
}

fn parse_combined_direct_forward(value: &str, direction: ForwardDirection) -> Option<ForwardRule> {
    let parts = value.split(':').collect::<Vec<_>>();

    match parts.as_slice() {
        [bind_port, target_host, target_port] => {
            let bind_port = parse_port(bind_port)?;
            let target_port = parse_port(target_port)?;
            Some(direction.rule(None, bind_port, target_host.to_string(), target_port))
        }
        [bind_host, bind_port, target_host, target_port] => {
            let bind_port = parse_port(bind_port)?;
            let target_port = parse_port(target_port)?;
            Some(direction.rule(
                Some((*bind_host).to_string()),
                bind_port,
                (*target_host).to_string(),
                target_port,
            ))
        }
        _ => None,
    }
}

fn parse_dynamic_forward(values: Vec<String>) -> Option<ForwardRule> {
    match values.as_slice() {
        [listen] => {
            let (bind_host, bind_port) = parse_bind_endpoint(listen)?;
            Some(ForwardRule::Dynamic {
                bind_host,
                bind_port,
            })
        }
        _ => None,
    }
}

fn parse_bind_endpoint(value: &str) -> Option<(Option<String>, u16)> {
    let parts = value.split(':').collect::<Vec<_>>();

    match parts.as_slice() {
        [port] => Some((None, parse_port(port)?)),
        [host, port] => Some((Some((*host).to_string()), parse_port(port)?)),
        _ => None,
    }
}

fn parse_target_endpoint(value: &str) -> Option<(String, u16)> {
    let parts = value.rsplit_once(':')?;
    let target_port = parse_port(parts.1)?;
    Some((parts.0.to_string(), target_port))
}

fn parse_port(value: &str) -> Option<u16> {
    let port = value.parse::<u16>().ok()?;
    (port > 0).then_some(port)
}

fn first_value(values: Vec<String>) -> Option<String> {
    values.into_iter().next().filter(|value| !value.is_empty())
}

fn is_literal_host_alias(alias: &str) -> bool {
    !alias.is_empty() && !alias.starts_with('!') && !alias.contains('*') && !alias.contains('?')
}

fn expand_home(path: &str) -> String {
    if let Some(stripped) = path.strip_prefix("~/")
        && let Some(home) = std::env::var_os("HOME")
    {
        return std::path::PathBuf::from(home)
            .join(stripped)
            .display()
            .to_string();
    }

    path.to_string()
}

#[derive(Debug, Clone, Copy)]
enum ForwardDirection {
    Local,
    Remote,
}

impl ForwardDirection {
    fn rule(
        self,
        bind_host: Option<String>,
        bind_port: u16,
        target_host: String,
        target_port: u16,
    ) -> ForwardRule {
        match self {
            Self::Local => ForwardRule::Local {
                bind_host,
                bind_port,
                target_host,
                target_port,
            },
            Self::Remote => ForwardRule::Remote {
                bind_host,
                bind_port,
                target_host,
                target_port,
            },
        }
    }
}
