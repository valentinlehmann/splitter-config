use serde::Serialize;
use serialport::{SerialPort, SerialPortType};
use std::{
    io::ErrorKind,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, String>;
type Port = Box<dyn SerialPort>;

#[derive(Serialize, Debug)]
pub struct Scan {
    ports: Vec<String>,
    errors: Vec<String>,
}

#[derive(Serialize, Debug, Default)]
pub struct Reply {
    model: String,
    count: u8,
    response: String,
    status: String,
    firmware: String,
    temperature: String,
    hdcp: String,
    warnings: Vec<String>,
}

fn candidates() -> Result<Vec<String>> {
    let mut list = serialport::available_ports()
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(
            |p| matches!(&p.port_type,SerialPortType::UsbPort(i) if i.vid==0x1a86 && i.pid==0x7523),
        )
        .map(|p| p.port_name)
        .filter(|p| !cfg!(target_os = "macos") || p.starts_with("/dev/cu."))
        .collect::<Vec<_>>();
    list.sort();
    Ok(list)
}

pub fn discover() -> Result<Scan> {
    let mut scan = Scan {
        ports: vec![],
        errors: vec![],
    };
    for path in candidates()? {
        match probe(&path) {
            Ok(_) => scan.ports.push(path),
            Err(e) => scan.errors.push(format!("{path} — {e}")),
        }
    }
    Ok(scan)
}

fn identify(line: &str) -> Option<u8> {
    let lower = line.to_ascii_lowercase();
    let n = lower
        .strip_prefix("1x")?
        .strip_suffix(" hdmi2.1 splitter")?
        .parse()
        .ok()?;
    (1..=8).contains(&n).then_some(n)
}

fn probe(path: &str) -> Result<(Port, Reply)> {
    let mut port = serialport::new(path, 115200)
        .timeout(Duration::from_millis(20))
        .flow_control(serialport::FlowControl::None)
        .open()
        .map_err(|e| {
            format!("Cannot open port (busy or disconnected). Close other serial tools. {e}")
        })?;
    port.clear(serialport::ClearBuffer::All)
        .map_err(|e| e.to_string())?;
    let raw = send(&mut port, "r type!")?;
    for line in raw.lines() {
        if let Some(count) = identify(line) {
            return Ok((
                port,
                Reply {
                    model: line.into(),
                    count,
                    ..Default::default()
                },
            ));
        }
    }
    Err(format!("Unexpected model: {raw}"))
}

fn receive(port: &mut Port, timeout: u64) -> Result<Vec<u8>> {
    let start = Instant::now();
    let mut last = start;
    let mut buf = [0; 4096];
    let mut bytes = Vec::new();
    loop {
        if start.elapsed() > Duration::from_secs(8) || bytes.len() > 65536 {
            return Err("Response too long".into());
        }
        match port.read(&mut buf) {
            Ok(0) => (),
            Ok(n) => {
                bytes.extend_from_slice(&buf[..n]);
                last = Instant::now()
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::TimedOut | ErrorKind::Interrupted | ErrorKind::WouldBlock
                ) => {}
            Err(e) => return Err(e.to_string()),
        }
        if last.elapsed() >= Duration::from_millis(if bytes.is_empty() { timeout } else { 150 }) {
            break;
        }
    }
    if bytes.is_empty() {
        return Err("No reply. Check the connection and firmware support.".into());
    }
    Ok(bytes)
}

fn send(port: &mut Port, cmd: &str) -> Result<String> {
    port.write_all(format!("{cmd}\r\n").as_bytes())
        .map_err(|e| e.to_string())?;
    let bytes = receive(port, 1000).map_err(|e| format!("{cmd} — {e}"))?;
    if cmd == "r user edid!" && !bytes.is_ascii() {
        return Ok(bytes
            .chunks(16)
            .map(|row| {
                row.iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let text = String::from_utf8_lossy(&bytes)
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    if text.to_lowercase().contains("out of range") {
        return Err(text);
    }
    Ok(text)
}

fn valid(cmd: &str, count: u8) -> bool {
    match cmd.split(' ').collect::<Vec<_>>().as_slice() {
        ["r", "output", x, "stream!"] | ["s", "output", x, "stream" | "bypass", "0!" | "1!"] => {
            x.len() == 1 && x.parse::<u8>().is_ok_and(|n| n <= count)
        }
        _ => matches!(
            cmd,
            "help!"
                | "status!"
                | "r type!"
                | "r fw version!"
                | "r temperature!"
                | "r power!"
                | "power 0!"
                | "power 1!"
                | "reboot!"
                | "reset!"
                | "r user edid!"
                | "s user edid!"
                | "r output hdcp!"
                | "s output hdcp 0!"
                | "s output hdcp 1!"
                | "refresh"
        ),
    }
}

fn check_edid(data: &[u8]) -> Result<()> {
    if data.len() != 256
        || !data.starts_with(&[0, 255, 255, 255, 255, 255, 255, 0])
        || data[126] != 1
        || data
            .chunks(128)
            .any(|block| block.iter().copied().fold(0u8, u8::wrapping_add) != 0)
    {
        return Err("Expected a 256-byte EDID with one extension and valid checksums.".into());
    }
    Ok(())
}

fn upload(port: &mut Port, data: &[u8]) -> Result<String> {
    check_edid(data)?;
    let prompt = send(port, "s user edid!")?;
    if !prompt.to_lowercase().contains("send the edid file") {
        return Err(prompt);
    }
    for chunk in data.chunks(13) {
        port.write_all(chunk).map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(20));
    }
    let result =
        receive(port, 4000).map_err(|_| "Upload unconfirmed. Check the device before retrying.")?;
    Ok(format!("{prompt}\n{}", String::from_utf8_lossy(&result)))
}

pub fn transact(path: &str, cmd: &str, data: Option<Vec<u8>>) -> Result<Reply> {
    if !candidates()?.iter().any(|p| p == path) {
        return Err("Splitter disconnected".into());
    }
    let (mut port, mut reply) = probe(path)?;
    if !valid(cmd, reply.count) {
        return Err("Invalid command or output".into());
    }
    if cmd == "s user edid!" {
        reply.response = upload(&mut port, &data.unwrap_or_default())?;
        return Ok(reply);
    }
    if cmd != "refresh" {
        reply.response = send(&mut port, cmd)?;
        if !cmd.starts_with("s output hdcp ") {
            return Ok(reply);
        }
    }
    let mut read = |cmd| {
        send(&mut port, cmd).unwrap_or_else(|e| {
            reply.warnings.push(e);
            String::new()
        })
    };
    reply.hdcp = read("r output hdcp!");
    if cmd != "refresh" {
        let expected = if cmd.ends_with("0!") {
            "user mode on"
        } else {
            "user mode off"
        };
        if !reply.hdcp.to_lowercase().ends_with(expected) {
            return Err(format!(
                "HDCP change unconfirmed. Read back: {}",
                reply.hdcp
            ));
        }
        return Ok(reply);
    }
    reply.status = read("status!");
    if reply.status.is_empty() {
        reply.status = read("r power!")
    }
    reply.firmware = read("r fw version!");
    reply.temperature = read("r temperature!");
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol() {
        assert_eq!(identify("1x4 HDMI2.1 Splitter"), Some(4));
        assert_eq!(identify("USB Serial"), None);
        assert!(valid("s output 0 bypass 1!", 2));
        assert!(valid("r output 8 stream!", 8));
        assert!(!valid("s output 5 stream 1!", 4));
        assert!(!valid("help!reset!", 4));
        assert!(check_edid(&[0; 256]).is_err());
    }
    #[test]
    #[ignore]
    fn hardware() {
        let scan = discover().unwrap();
        println!("{scan:?}");
        assert_eq!(scan.ports.len(), 1);
        let path = &scan.ports[0];
        let r = transact(path, "refresh", None).unwrap();
        println!("{r:#?}");
        assert!(r.status.contains("power"));
        for cmd in ["help!", "r power!", "r output 0 stream!", "r user edid!"] {
            println!("{cmd} {:?}", transact(path, cmd, None).map(|r| r.response));
        }
    }
}

#[test]
#[ignore]
fn hdcp_round_trip() {
    let ports = discover().unwrap().ports;
    assert_eq!(ports.len(), 1);
    let path = &ports[0];
    let before = transact(path, "r output hdcp!", None).unwrap().response;
    assert_eq!(before, "output: user mode off");
    let changed = transact(path, "s output hdcp 0!", None);
    let restored = transact(path, "s output hdcp 1!", None).unwrap();
    println!("Changed: {changed:?}\nRestored: {restored:?}");
    assert_eq!(restored.hdcp, before);
    assert_eq!(changed.unwrap().hdcp, "output: user mode on");
}
