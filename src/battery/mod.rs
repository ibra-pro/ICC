//! Battery device abstraction. The Windows adapter reuses the BatteryHub library.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatteryDevice {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub connection: String,
    pub percent: Option<u8>,
    pub charging: bool,
    pub connected: bool,
}

#[cfg(windows)]
pub fn discover() -> Vec<BatteryDevice> {
    batteryhub::poll_all_devices()
        .into_iter()
        .map(|device| BatteryDevice {
            key: device.key,
            name: device.name,
            kind: device.kind.label_en().to_owned(),
            connection: device.via,
            percent: u8::try_from(device.percent).ok().filter(|p| *p <= 100),
            charging: device.charging,
            connected: device.connected,
        })
        .collect()
}

#[cfg(not(windows))]
pub fn discover() -> Vec<BatteryDevice> {
    Vec::new()
}
