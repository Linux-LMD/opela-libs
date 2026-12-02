//! Batteries des périphériques Bluetooth vues par le noyau (`/sys/class/power_supply`) : port de
//! `libs/opela/config/bluetooth`. Utile pour les périphériques HID dont BlueZ ne publie pas
//! `org.bluez.Battery1` : le noyau les expose avec l'adresse Bluetooth dans `HID_UNIQ`.

use std::fs;
use std::path::Path;

/// Répertoire des sources d'alimentation du noyau.
pub const POWER_DIR: &str = "/sys/class/power_supply";

const ADDRESS_LENGTH: usize = 17;

/// Niveau de charge qualitatif (`capacity_level` du noyau), par seuil en pourcents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Critical = 5,
    Low = 20,
    Normal = 60,
    High = 80,
    Full = 100,
}

impl Level {
    /// Lit un `capacity_level` du noyau (« Low », « Normal », ...), sans tenir compte de la casse.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "critical" => Some(Self::Critical),
            "low" => Some(Self::Low),
            "normal" => Some(Self::Normal),
            "high" => Some(Self::High),
            "full" => Some(Self::Full),
            _ => None,
        }
    }

    /// Niveau qualitatif d'un pourcentage : le premier seuil qu'il ne dépasse pas.
    pub fn from_percent(percent: u8) -> Self {
        match percent {
            0..=5 => Self::Critical,
            6..=20 => Self::Low,
            21..=60 => Self::Normal,
            61..=80 => Self::High,
            _ => Self::Full,
        }
    }

    /// Seuil en pourcents.
    pub fn percent(self) -> u8 {
        self as u8
    }
}

/// Charge d'une batterie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Power {
    pub percent: u8,
    pub charging: bool,
}

/// Lit un entier de capacité ; les valeurs aberrantes (> 255) sont refusées, le reste plafonné à 100.
pub fn parse_capacity(text: &str) -> Option<u8> {
    let value: u32 = text.trim().parse().ok()?;
    if value > 255 {
        return None;
    }
    Some(value.min(100) as u8)
}

/// Vrai pour une adresse « AA:BB:CC:DD:EE:FF ».
pub fn is_address(text: &str) -> bool {
    text.len() == ADDRESS_LENGTH
        && text.bytes().enumerate().all(|(i, b)| {
            if i % 3 == 2 {
                b == b':'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

/// Adresse (en majuscules) de la ligne `HID_UNIQ=` d'un fichier `uevent`.
pub fn address_in(uevent: &str) -> Option<String> {
    let uniq = uevent.lines().find_map(|line| line.strip_prefix("HID_UNIQ="))?;
    is_address(uniq).then(|| uniq.to_ascii_uppercase())
}

fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_owned())
}

/// Charge de la source d'alimentation `supply` (un dossier de `power_supply`).
pub fn read_power(supply: &Path) -> Option<Power> {
    let percent = match read(&supply.join("capacity")).as_deref().and_then(parse_capacity) {
        Some(percent) => percent,
        None => Level::parse(&read(&supply.join("capacity_level"))?)?.percent(),
    };
    let charging = read(&supply.join("status")).is_some_and(|s| s.eq_ignore_ascii_case("Charging"));
    Some(Power { percent, charging })
}

/// Charge du périphérique d'adresse `address`, cherchée dans `dir` (normalement [`POWER_DIR`]).
pub fn battery_in(dir: &Path, address: &str) -> Option<Power> {
    let wanted = address.to_ascii_uppercase();
    fs::read_dir(dir).ok()?.flatten().find_map(|entry| {
        let supply = entry.path();
        let uevent = read(&supply.join("device/uevent"))?;
        (address_in(&uevent)? == wanted)
            .then(|| read_power(&supply))
            .flatten()
    })
}

/// Charge du périphérique Bluetooth d'adresse `address` d'après le noyau.
pub fn battery_of(address: &str) -> Option<Power> {
    battery_in(Path::new(POWER_DIR), address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_validation() {
        assert!(is_address("AA:bb:00:11:22:3F"));
        assert!(!is_address("AA:bb:00:11:22"));
        assert!(!is_address("AA-bb-00-11-22-3F"));
        assert!(!is_address("GG:bb:00:11:22:3F"));
    }

    #[test]
    fn address_from_uevent() {
        let text = "DRIVER=hid\nHID_ID=0005:00001\nHID_UNIQ=aa:bb:cc:dd:ee:ff\nHID_NAME=x";
        assert_eq!(address_in(text).as_deref(), Some("AA:BB:CC:DD:EE:FF"));
        assert_eq!(address_in("HID_UNIQ=nope"), None);
        assert_eq!(address_in("DRIVER=hid"), None);
    }

    #[test]
    fn capacity_and_levels() {
        assert_eq!(parse_capacity(" 57\n"), Some(57));
        assert_eq!(parse_capacity("150"), Some(100));
        assert_eq!(parse_capacity("300"), None);
        assert_eq!(parse_capacity("-1"), None);
        assert_eq!(Level::parse("Low\n"), Some(Level::Low));
        assert_eq!(Level::parse("Unknown"), None);
        assert_eq!(Level::from_percent(4), Level::Critical);
        assert_eq!(Level::from_percent(60), Level::Normal);
        assert_eq!(Level::from_percent(100), Level::Full);
        assert!(Level::Low < Level::High);
    }

    #[test]
    fn finds_battery_in_a_fake_sysfs() {
        let root = std::env::temp_dir().join(format!("opela-power-{}", std::process::id()));
        let supply = root.join("hid-aa:bb:cc:dd:ee:ff-battery");
        fs::create_dir_all(supply.join("device")).unwrap();
        fs::write(supply.join("device/uevent"), "HID_UNIQ=aa:bb:cc:dd:ee:ff\n").unwrap();
        fs::write(supply.join("capacity"), "42\n").unwrap();
        fs::write(supply.join("status"), "Charging\n").unwrap();

        let power = battery_in(&root, "AA:BB:CC:DD:EE:FF");
        assert_eq!(
            power,
            Some(Power {
                percent: 42,
                charging: true
            })
        );
        assert_eq!(battery_in(&root, "00:00:00:00:00:00"), None);
        fs::remove_dir_all(&root).unwrap();
    }
}
