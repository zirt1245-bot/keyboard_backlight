use std::io;
use std::net::UdpSocket;
use std::thread::sleep;
use std::time::Duration;

const E131_HEADER_ID: &[u8; 12] = b"ASC-E1.17\0\0\0";

pub fn run_e131_server<F>(bind_addr: &str, mut apply_color: F) -> io::Result<()>
where
    F: FnMut(u8, u8, u8),
{
    let socket = UdpSocket::bind(bind_addr)?;
    socket.set_nonblocking(true)?;

    let mut buf = [0u8; 640];
    let mut last_rgb: Option<(u8, u8, u8)> = None;

    const MAX_DRAIN_PER_PASS: usize = 128;

    loop {
        let (len, _addr) = match socket.recv_from(&mut buf) {
            Ok(received) => received,
            // Пакетов пока нет — короткая пауза, чтобы не жечь CPU вхолостую
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                sleep(Duration::from_millis(1));
                continue;
            }
            Err(e) => return Err(e),
        };

        // Первый пакет за проход + всё, что уже успело накопиться.
        // Оставляем последний валидный цвет, остальные кадры отбрасываем.
        let mut latest_rgb = parse_e131_packet(&buf[..len]);

        for _ in 0..MAX_DRAIN_PER_PASS {
            match socket.recv_from(&mut buf) {
                Ok((len, _addr)) => {
                    if let Some(rgb) = parse_e131_packet(&buf[..len]) {
                        latest_rgb = Some(rgb);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }

        // Обновляем подсветку только если итоговый цвет реально изменился
        if let Some(rgb) = latest_rgb {
            if last_rgb != Some(rgb) {
                apply_color(rgb.0, rgb.1, rgb.2);
                last_rgb = Some(rgb);
            }
        }
    }
}

pub fn _run_ddp_server() {
    todo!()
}

fn parse_e131_packet(packet: &[u8]) -> Option<(u8, u8, u8)> {
    // 4..16   — ACN packet identifier ("ASC-E1.17\0\0\0")
    // 18..22  — вектор DMP (0x00000004)
    // 125     — start code (0x00 = данные RGB)
    // 126..129 — первый пиксель
    if packet.len() >= 129
        && &packet[4..16] == E131_HEADER_ID
        && &packet[18..22] == &[0, 0, 0, 4]
        && packet[125] == 0
    {
        Some((packet[126], packet[127], packet[128]))
    } else {
        None
    }
}
