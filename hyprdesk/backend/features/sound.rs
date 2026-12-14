// Sound through pactl on PipeWire or PulseAudio / Sonido con pactl en PipeWire o PulseAudio

use serde_json::Value;
use std::collections::HashMap;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Output,
    Input,
}

impl Kind {
    fn noun(self) -> &'static str {
        match self {
            Kind::Output => "sink",
            Kind::Input => "source",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub name: String,
    pub label: String,
    pub volume: u32,
    pub muted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    pub index: u32,
    pub app: String,
    pub volume: u32,
    pub muted: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mixer {
    pub outputs: Vec<Device>,
    pub inputs: Vec<Device>,
    pub default_output: String,
    pub default_input: String,
    pub streams: Vec<Stream>,
}

impl Mixer {
    pub fn devices(&self, kind: Kind) -> &[Device] {
        match kind {
            Kind::Output => &self.outputs,
            Kind::Input => &self.inputs,
        }
    }

    pub fn default_name(&self, kind: Kind) -> &str {
        match kind {
            Kind::Output => &self.default_output,
            Kind::Input => &self.default_input,
        }
    }

    pub fn default_device(&self, kind: Kind) -> Option<&Device> {
        let name = self.default_name(kind);
        self.devices(kind).iter().find(|device| device.name == name)
    }
}

// English output is needed to parse it / Hace falta la salida en inglés para leerla
fn pactl(args: &[&str]) -> Result<String, String> {
    let output = Command::new("pactl")
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map_err(|error| format!("pactl: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

// pactl writes null as plain text / pactl escribe null como texto normal
fn text(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty() && *text != "(null)")
}

fn average_volume(volume: &Value) -> u32 {
    let levels: Vec<u32> = volume
        .as_object()
        .into_iter()
        .flat_map(|channels| channels.values())
        .filter_map(|channel| text(&channel["value_percent"])?.trim_end_matches('%').parse().ok())
        .collect();
    if levels.is_empty() {
        0
    } else {
        levels.iter().sum::<u32>() / levels.len() as u32
    }
}

// The JSON output loses accents / La salida JSON pierde las tildes
fn descriptions(listing: &str) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let mut name = None;
    for line in listing.lines().map(str::trim) {
        if let Some(value) = line.strip_prefix("Name: ") {
            name = Some(value.to_string());
        } else if let (Some(value), Some(current)) = (line.strip_prefix("Description: "), name.take()) {
            found.insert(current, value.to_string());
        }
    }
    found
}

fn parse_devices(json: &str, labels: &HashMap<String, String>) -> Vec<Device> {
    let list: Vec<Value> = serde_json::from_str(json).unwrap_or_default();
    list.iter()
        .filter(|device| text(&device["properties"]["device.class"]) != Some("monitor"))
        .filter_map(|device| {
            let name = text(&device["name"])?.to_string();
            let label = labels
                .get(&name)
                .cloned()
                .or_else(|| text(&device["description"]).map(str::to_string))
                .unwrap_or_else(|| name.clone());
            Some(Device {
                label,
                volume: average_volume(&device["volume"]),
                muted: device["mute"].as_bool().unwrap_or(false),
                name,
            })
        })
        .collect()
}

fn parse_streams(json: &str) -> Vec<Stream> {
    let list: Vec<Value> = serde_json::from_str(json).unwrap_or_default();
    list.iter()
        .filter_map(|stream| {
            let index = stream["index"].as_u64()? as u32;
            let properties = &stream["properties"];
            let app = ["application.name", "application.process.binary", "media.name"]
                .iter()
                .find_map(|key| text(&properties[*key]))
                .map(str::to_string)
                .unwrap_or_else(|| format!("#{index}"));
            Some(Stream {
                index,
                app,
                volume: average_volume(&stream["volume"]),
                muted: stream["mute"].as_bool().unwrap_or(false),
            })
        })
        .collect()
}

fn devices(kind: Kind) -> Vec<Device> {
    let plural = format!("{}s", kind.noun());
    let labels = descriptions(&pactl(&["list", &plural]).unwrap_or_default());
    parse_devices(&pactl(&["-f", "json", "list", &plural]).unwrap_or_default(), &labels)
}

// None when there is no sound server / None si no hay servidor de sonido
pub fn read() -> Option<Mixer> {
    pactl(&["info"]).ok()?;
    Some(Mixer {
        outputs: devices(Kind::Output),
        inputs: devices(Kind::Input),
        default_output: pactl(&["get-default-sink"]).unwrap_or_default(),
        default_input: pactl(&["get-default-source"]).unwrap_or_default(),
        streams: parse_streams(&pactl(&["-f", "json", "list", "sink-inputs"]).unwrap_or_default()),
    })
}

fn flag(enabled: bool) -> &'static str {
    if enabled { "1" } else { "0" }
}

pub fn set_default(kind: Kind, name: &str) -> Result<(), String> {
    pactl(&[&format!("set-default-{}", kind.noun()), name]).map(drop)
}

pub fn set_volume(kind: Kind, name: &str, percent: u32) -> Result<(), String> {
    pactl(&[&format!("set-{}-volume", kind.noun()), name, &format!("{percent}%")]).map(drop)
}

pub fn set_mute(kind: Kind, name: &str, muted: bool) -> Result<(), String> {
    pactl(&[&format!("set-{}-mute", kind.noun()), name, flag(muted)]).map(drop)
}

pub fn set_stream_volume(index: u32, percent: u32) -> Result<(), String> {
    pactl(&["set-sink-input-volume", &index.to_string(), &format!("{percent}%")]).map(drop)
}

pub fn set_stream_mute(index: u32, muted: bool) -> Result<(), String> {
    pactl(&["set-sink-input-mute", &index.to_string(), flag(muted)]).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SINKS: &str = r#"[{"index":51,"name":"alsa_output.analog","description":"(null)","mute":false,"volume":{"front-left":{"value_percent":"70%"},"front-right":{"value_percent":"60%"}},"properties":{"device.class":"sound"}},
        {"index":52,"name":"alsa_output.analog.monitor","description":"(null)","mute":false,"volume":{},"properties":{"device.class":"monitor"}}]"#;

    #[test]
    fn devices_keep_their_accents_and_skip_monitors() {
        let labels =
            descriptions("Sink #51\n\tName: alsa_output.analog\n\tDescription: Estéreo analógico\n\tDriver: x\n");
        let devices = parse_devices(SINKS, &labels);
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].label, "Estéreo analógico");
        assert_eq!(devices[0].volume, 65);
    }

    #[test]
    fn streams_fall_back_to_the_binary_name() {
        let json = r#"[{"index":7,"mute":true,"volume":{"mono":{"value_percent":"153%"}},"properties":{"application.name":"(null)","application.process.binary":"mpv"}}]"#;
        assert_eq!(
            parse_streams(json),
            [Stream {
                index: 7,
                app: "mpv".into(),
                volume: 153,
                muted: true
            }]
        );
    }
}
