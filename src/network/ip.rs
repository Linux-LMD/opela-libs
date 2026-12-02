//! Réglages IPv4 et IPv6 d'un profil : lecture vers un formulaire, validation et réécriture.

use std::net::{Ipv4Addr, Ipv6Addr};

use super::model::{Props, Settings, Value};

/// Famille d'adresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    V4,
    V6,
}

impl Family {
    fn label(self) -> &'static str {
        match self {
            Self::V4 => "IPv4",
            Self::V6 => "IPv6",
        }
    }

    fn section(self) -> &'static str {
        match self {
            Self::V4 => "ipv4",
            Self::V6 => "ipv6",
        }
    }

    fn longest_prefix(self) -> u32 {
        match self {
            Self::V4 => 32,
            Self::V6 => 128,
        }
    }

    fn default_prefix(self) -> &'static str {
        match self {
            Self::V4 => "24",
            Self::V6 => "64",
        }
    }
}

/// Formulaire IP d'une famille. Tous les champs sont du texte, comme dans l'interface.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IpFamilyForm {
    /// « auto », « manual », « disabled », « link-local », « shared », « ignore »...
    pub method: String,
    pub address: String,
    /// Longueur du préfixe ou, en IPv4, masque (`255.255.255.0`).
    pub prefix: String,
    pub gateway: String,
    /// Adresses séparées par des virgules ; vide : serveurs automatiques.
    pub dns: String,
}

/// Formulaire IP d'un profil.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IpForm {
    pub ipv4: IpFamilyForm,
    pub ipv6: IpFamilyForm,
}

impl IpForm {
    fn family(&self, family: Family) -> &IpFamilyForm {
        match family {
            Family::V4 => &self.ipv4,
            Family::V6 => &self.ipv6,
        }
    }
}

/// Adresse sous forme d'octets de 4 (IPv4) ou 16 (IPv6) éléments.
fn parse_address(text: &str, family: Family) -> Option<Vec<u8>> {
    match family {
        Family::V4 => text.parse::<Ipv4Addr>().ok().map(|a| a.octets().to_vec()),
        Family::V6 => text.parse::<Ipv6Addr>().ok().map(|a| a.octets().to_vec()),
    }
}

/// « 24 » ou, en IPv4, « 255.255.255.0 ».
fn parse_prefix(text: &str, family: Family) -> Option<u32> {
    if let Ok(prefix) = text.parse::<u32>() {
        return (1..=family.longest_prefix()).contains(&prefix).then_some(prefix);
    }
    if family != Family::V4 {
        return None;
    }
    let mask = u32::from(text.parse::<Ipv4Addr>().ok()?);
    let ones = mask.leading_ones();
    // Les bits à 1 doivent se suivre.
    (ones != 0 && mask.count_ones() == ones).then_some(ones)
}

fn split_list(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|part| !part.is_empty())
}

/// Forme abrégée d'une adresse IPv6 de 16 octets ; vide si la taille ne convient pas.
#[must_use]
pub fn format_ipv6(address: &[u8]) -> String {
    <[u8; 16]>::try_from(address)
        .map(|bytes| Ipv6Addr::from(bytes).to_string())
        .unwrap_or_default()
}

fn read_dns(section: Option<&Props>, family: Family) -> String {
    let Some(value) = section.and_then(|s| s.get("dns")) else {
        return String::new();
    };
    let servers: Vec<String> = match (family, value) {
        // Chaque entier contient les quatre octets de l'adresse, dans l'ordre du réseau.
        (Family::V4, Value::UintList(list)) => list
            .iter()
            .map(|server| Ipv4Addr::from(server.to_ne_bytes()).to_string())
            .collect(),
        (Family::V6, Value::BytesList(list)) => list
            .iter()
            .filter(|server| server.len() == 16)
            .map(|server| format_ipv6(server))
            .collect(),
        _ => Vec::new(),
    };
    servers.join(", ")
}

/// Lit le formulaire d'un profil.
#[must_use]
pub fn read_form(profile: &Settings) -> IpForm {
    let read = |family: Family| {
        let section = profile.get(family.section());
        let first = match section.and_then(|s| s.get("address-data")) {
            Some(Value::MapList(list)) => list.first(),
            _ => None,
        };
        let text = |props: Option<&Props>, key: &str| {
            props
                .and_then(|p| p.get(key))
                .map(|v| match v {
                    Value::Str(s) | Value::Path(s) => s.clone(),
                    other => other.as_u32().to_string(),
                })
                .unwrap_or_default()
        };
        IpFamilyForm {
            method: section
                .and_then(|s| s.get("method"))
                .map_or_else(|| "auto".to_owned(), |v| v.as_str().to_owned()),
            address: text(first, "address"),
            prefix: if first.is_some_and(|f| f.contains_key("prefix")) {
                text(first, "prefix")
            } else {
                family.default_prefix().to_owned()
            },
            gateway: text(section, "gateway"),
            dns: read_dns(section, family),
        }
    };
    IpForm {
        ipv4: read(Family::V4),
        ipv6: read(Family::V6),
    }
}

fn write_family(section: &mut Props, family: Family, form: &IpFamilyForm) -> Result<(), String> {
    let label = family.label();
    let method = form.method.trim();
    if method.is_empty() {
        return Err(format!("{label} : choisissez un mode."));
    }
    section.insert("method".into(), method.into());

    if method == "manual" {
        let address = form.address.trim();
        if parse_address(address, family).is_none() {
            return Err(format!("{label} : adresse invalide."));
        }
        let Some(prefix) = parse_prefix(form.prefix.trim(), family) else {
            return Err(format!("{label} : longueur de préfixe ou masque invalide."));
        };
        let gateway = form.gateway.trim();
        if !gateway.is_empty() && parse_address(gateway, family).is_none() {
            return Err(format!("{label} : passerelle invalide."));
        }
        // Seule la première adresse est modifiée : les suivantes sont conservées.
        let mut addresses = match section.remove("address-data") {
            Some(Value::MapList(list)) => list,
            _ => Vec::new(),
        };
        let first = Props::from([
            ("address".to_owned(), Value::from(address)),
            ("prefix".to_owned(), Value::U32(prefix)),
        ]);
        if let Some(slot) = addresses.first_mut() {
            *slot = first;
        } else {
            addresses.push(first);
        }
        section.insert("address-data".into(), Value::MapList(addresses));
        if gateway.is_empty() {
            section.remove("gateway");
        } else {
            section.insert("gateway".into(), gateway.into());
        }
    } else {
        section.remove("address-data");
        section.remove("gateway");
    }

    section.remove("dns");
    section.remove("dns-data");
    section.remove("ignore-auto-dns");
    if method != "auto" && method != "manual" {
        return Ok(());
    }

    let servers: Vec<&str> = split_list(&form.dns).collect();
    if servers.is_empty() {
        return Ok(());
    }
    let mut ipv4 = Vec::new();
    let mut ipv6 = Vec::new();
    for server in servers {
        let Some(bytes) = parse_address(server, family) else {
            return Err(format!("{label} : serveur DNS invalide « {server} »."));
        };
        match <[u8; 4]>::try_from(bytes.as_slice()) {
            Ok(octets) => ipv4.push(u32::from_ne_bytes(octets)),
            Err(_) => ipv6.push(bytes),
        }
    }
    section.insert(
        "dns".into(),
        match family {
            Family::V4 => Value::UintList(ipv4),
            Family::V6 => Value::BytesList(ipv6),
        },
    );
    section.insert("ignore-auto-dns".into(), Value::Bool(true));
    Ok(())
}

fn apply_form(original: &IpForm, profile: &mut Settings, form: &IpForm) -> Result<(), String> {
    let mut result = profile.clone();
    for family in [Family::V4, Family::V6] {
        if form.family(family) == original.family(family) {
            continue;
        }
        write_family(
            result.entry(family.section().to_owned()).or_default(),
            family,
            form.family(family),
        )?;
    }
    *profile = result;
    Ok(())
}

/// Reporte dans le profil les seules familles modifiées par rapport à [`read_form`]`(profile)`.
/// En cas d'erreur (message en français), le profil est inchangé.
pub fn write_form(profile: &mut Settings, form: &IpForm) -> Result<(), String> {
    let original = read_form(profile);
    apply_form(&original, profile, form)
}

/// Valide `form` par rapport au formulaire `original` du profil, sans rien écrire : seules les
/// familles modifiées sont contrôlées.
pub fn check_form(original: &IpForm, form: &IpForm) -> Result<(), String> {
    apply_form(original, &mut Settings::new(), form)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manual() -> IpFamilyForm {
        IpFamilyForm {
            method: "manual".into(),
            address: "192.168.1.10".into(),
            prefix: "24".into(),
            gateway: "192.168.1.1".into(),
            dns: "1.1.1.1, 9.9.9.9".into(),
        }
    }

    #[test]
    fn format_ipv6_abbreviates_loopback() {
        let mut loopback = [0_u8; 16];
        loopback[15] = 1;
        assert_eq!(format_ipv6(&loopback), "::1");
    }

    #[test]
    fn format_ipv6_rejects_wrong_size() {
        assert_eq!(format_ipv6(&[0; 4]), "");
    }

    #[test]
    fn empty_profile_reads_defaults() {
        let form = read_form(&Settings::new());
        assert_eq!(form.ipv4.method, "auto");
        assert_eq!(form.ipv4.prefix, "24");
        assert_eq!(form.ipv6.prefix, "64");
        assert!(form.ipv4.address.is_empty() && form.ipv4.dns.is_empty());
    }

    #[test]
    fn prefix_accepts_length_and_mask() {
        assert_eq!(parse_prefix("24", Family::V4), Some(24));
        assert_eq!(parse_prefix("255.255.255.0", Family::V4), Some(24));
        assert_eq!(parse_prefix("255.255.240.0", Family::V4), Some(20));
        assert_eq!(parse_prefix("64", Family::V6), Some(64));
    }

    #[test]
    fn prefix_rejects_invalid() {
        assert_eq!(parse_prefix("0", Family::V4), None);
        assert_eq!(parse_prefix("33", Family::V4), None);
        assert_eq!(parse_prefix("129", Family::V6), None);
        assert_eq!(parse_prefix("255.0.255.0", Family::V4), None);
        assert_eq!(parse_prefix("0.0.0.0", Family::V4), None);
        assert_eq!(parse_prefix("255.255.255.0", Family::V6), None);
        assert_eq!(parse_prefix("abc", Family::V4), None);
    }

    #[test]
    fn manual_form_round_trips() {
        let mut profile = Settings::new();
        let mut form = read_form(&profile);
        form.ipv4 = manual();
        write_form(&mut profile, &form).expect("formulaire valide");
        assert_eq!(read_form(&profile).ipv4, manual());
        let section = &profile["ipv4"];
        assert_eq!(section["method"], Value::from("manual"));
        assert_eq!(section["ignore-auto-dns"], Value::Bool(true));
        assert_eq!(
            section["dns"],
            Value::UintList(vec![
                u32::from_ne_bytes([1, 1, 1, 1]),
                u32::from_ne_bytes([9, 9, 9, 9])
            ])
        );
    }

    #[test]
    fn mask_is_converted_to_prefix() {
        let mut profile = Settings::new();
        let mut form = read_form(&profile);
        form.ipv4 = IpFamilyForm {
            prefix: "255.255.0.0".into(),
            ..manual()
        };
        write_form(&mut profile, &form).expect("formulaire valide");
        assert_eq!(read_form(&profile).ipv4.prefix, "16");
    }

    #[test]
    fn invalid_fields_are_reported_and_profile_is_untouched() {
        let mut profile = Settings::new();
        let before = profile.clone();
        let mut form = read_form(&profile);
        for (family, edit, message) in [
            (
                IpFamilyForm {
                    address: "300.1.1.1".into(),
                    ..manual()
                },
                "adresse",
                "IPv4 : adresse invalide.",
            ),
            (
                IpFamilyForm {
                    prefix: "99".into(),
                    ..manual()
                },
                "préfixe",
                "IPv4 : longueur de préfixe ou masque invalide.",
            ),
            (
                IpFamilyForm {
                    gateway: "nope".into(),
                    ..manual()
                },
                "passerelle",
                "IPv4 : passerelle invalide.",
            ),
            (
                IpFamilyForm {
                    dns: "1.1.1.1 oops".into(),
                    ..manual()
                },
                "dns",
                "IPv4 : serveur DNS invalide « oops ».",
            ),
            (
                IpFamilyForm {
                    method: " ".into(),
                    ..manual()
                },
                "mode",
                "IPv4 : choisissez un mode.",
            ),
        ] {
            form.ipv4 = family;
            assert_eq!(write_form(&mut profile, &form), Err(message.to_owned()), "{edit}");
            assert_eq!(profile, before, "{edit}");
        }
    }

    #[test]
    fn unchanged_family_is_not_validated() {
        // Un profil existant au contenu étrange n'est pas rejeté tant qu'on n'y touche pas.
        let mut profile = Settings::new();
        profile.insert(
            "ipv6".into(),
            Props::from([("method".to_owned(), Value::from("manual"))]),
        );
        let mut form = read_form(&profile);
        form.ipv4 = manual();
        write_form(&mut profile, &form).expect("seule la famille IPv4 est modifiée");
        assert_eq!(profile["ipv6"]["method"], Value::from("manual"));
    }

    #[test]
    fn switching_to_auto_clears_manual_values_and_keeps_custom_dns() {
        let mut profile = Settings::new();
        let mut form = read_form(&profile);
        form.ipv4 = manual();
        write_form(&mut profile, &form).expect("formulaire valide");
        form.ipv4 = IpFamilyForm {
            method: "auto".into(),
            dns: "8.8.8.8".into(),
            ..IpFamilyForm::default()
        };
        write_form(&mut profile, &form).expect("formulaire valide");
        let section = &profile["ipv4"];
        assert!(!section.contains_key("address-data") && !section.contains_key("gateway"));
        assert_eq!(read_form(&profile).ipv4.dns, "8.8.8.8");
    }

    #[test]
    fn disabled_method_drops_dns() {
        let mut profile = Settings::new();
        let mut form = read_form(&profile);
        form.ipv4 = manual();
        write_form(&mut profile, &form).expect("formulaire valide");
        form.ipv4 = IpFamilyForm {
            method: "disabled".into(),
            dns: "8.8.8.8".into(),
            ..IpFamilyForm::default()
        };
        write_form(&mut profile, &form).expect("formulaire valide");
        assert_eq!(read_form(&profile).ipv4.dns, "");
    }

    #[test]
    fn only_first_address_is_replaced() {
        let mut profile = Settings::new();
        let extra = Props::from([
            ("address".to_owned(), Value::from("10.0.0.2")),
            ("prefix".to_owned(), Value::U32(8)),
        ]);
        profile.insert(
            "ipv4".into(),
            Props::from([
                ("method".to_owned(), Value::from("manual")),
                (
                    "address-data".to_owned(),
                    Value::MapList(vec![
                        Props::from([
                            ("address".to_owned(), Value::from("10.0.0.1")),
                            ("prefix".to_owned(), Value::U32(8)),
                        ]),
                        extra.clone(),
                    ]),
                ),
            ]),
        );
        let mut form = read_form(&profile);
        assert_eq!(form.ipv4.address, "10.0.0.1");
        form.ipv4.address = "10.0.0.9".into();
        write_form(&mut profile, &form).expect("formulaire valide");
        let Value::MapList(list) = &profile["ipv4"]["address-data"] else {
            panic!("address-data attendu");
        };
        assert_eq!(list.len(), 2);
        assert_eq!(list[0]["address"], Value::from("10.0.0.9"));
        assert_eq!(list[1], extra);
    }

    #[test]
    fn ipv6_manual_with_dns() {
        let mut profile = Settings::new();
        let mut form = read_form(&profile);
        form.ipv6 = IpFamilyForm {
            method: "manual".into(),
            address: "fd00::10".into(),
            prefix: "64".into(),
            gateway: "fd00::1".into(),
            dns: "2606:4700:4700::1111; fd00::1".into(),
        };
        write_form(&mut profile, &form).expect("formulaire valide");
        let read = read_form(&profile).ipv6;
        assert_eq!(read.address, "fd00::10");
        assert_eq!(read.dns, "2606:4700:4700::1111, fd00::1");
    }

    #[test]
    fn ipv6_rejects_ipv4_address() {
        let mut profile = Settings::new();
        let mut form = read_form(&profile);
        form.ipv6 = IpFamilyForm {
            method: "manual".into(),
            address: "192.168.1.1".into(),
            prefix: "64".into(),
            ..IpFamilyForm::default()
        };
        assert_eq!(
            write_form(&mut profile, &form),
            Err("IPv6 : adresse invalide.".to_owned())
        );
    }
}
