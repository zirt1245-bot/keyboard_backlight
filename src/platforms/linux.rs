use nix::unistd::{fork, setsid, ForkResult};
use std::fs::{self, OpenOptions};
use std::io;
use std::io::Write;
use std::net::UdpSocket;
use std::path::Path;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use crate::name_color::get_color_by_name;
use crate::platforms::rainbow::hsv_to_rgb;
use crate::platforms::{Color, KeyboardBackend};

pub const LED: &str =
    "/sys/devices/platform/tuxedo_keyboard/leds/rgb:kbd_backlight/multi_intensity";
pub const OFF_ON: &str = "/sys/devices/platform/tuxedo_keyboard/leds/rgb:kbd_backlight/brightness";
pub const PID_FILE: &str = "/tmp/backlight_background.pid";

const E131_HEADER_ID: &[u8; 12] = b"ASC-E1.17\0\0\0";

pub struct KeyboardController;

impl KeyboardBackend for KeyboardController {
    fn set_color(&self, color: super::Color) -> Result<(), String> {
        let (r, g, b) = match color {
            super::Color::Name(name) => get_color_by_name(name).map_err(|e| e.to_string())?,
            super::Color::Rgb(r, g, b) => (r, g, b),
        };

        let color_str = format!("{} {} {}", r, g, b);
        fs::write(LED, &color_str).map_err(|e| format!("Failed to write color: {}", e))
    }

    fn set_power(&self, on: bool) -> Result<(), String> {
        let value = if on { "255" } else { "0" };
        fs::write(OFF_ON, value).map_err(|e| format!("Failed to set power: {}", e))
    }

    /// Установка яркости. На Tuxedo клавиатуре яркость и включение/выключение
    /// пишут в один и тот же sysfs-файл (`brightness`), поэтому установка
    /// не нулевой яркости автоматически включает подсветку.
    fn set_brightness(&self, level: &str) -> Result<(), String> {
        let new_brightness = match level {
            s if s.ends_with('%') => {
                // Процент: 50% → ~127
                let percent = s
                    .trim_end_matches('%')
                    .parse::<f32>()
                    .map_err(|_| "Invalid percentage")?;
                ((percent / 100.0) * 255.0) as u16
            }
            s => {
                // Абсолютное значение 0..=255
                s.parse::<u16>().map_err(|_| "Invalid brightness value")?
            }
        };

        let final_brightness = (new_brightness.min(255)) as u8;
        fs::write(OFF_ON, final_brightness.to_string())
            .map_err(|e| format!("Failed to set brightness: {}", e))
    }

    fn set_background_rainbow(&self, on: bool) -> Result<(), String> {
        if !on {
            return self.stop_daemon();
        }

        // Проверяем, не запущен ли уже демон
        if Path::new(PID_FILE).exists() {
            if let Ok(pid_str) = fs::read_to_string(PID_FILE) {
                if let Ok(pid) = pid_str.trim().parse::<u32>() {
                    // kill -0 не посылает сигнал, только проверяет существование процесса
                    if let Ok(output) = Command::new("kill").arg("-0").arg(pid.to_string()).output()
                    {
                        if output.status.success() {
                            return Err("Background daemon already running".to_string());
                        }
                    }
                }
            }
        }

        match unsafe { fork() }.map_err(|_| "Fork failed".to_string())? {
            ForkResult::Parent { child } => {
                // Создаём PID-файл эксклюзивно (защита от гонки)
                let mut pid_file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(PID_FILE)
                    .map_err(|e| {
                        format!(
                            "Failed to create PID file (daemon may already be running): {}",
                            e
                        )
                    })?;
                writeln!(pid_file, "{}", child)
                    .map_err(|e| format!("Failed to write PID: {}", e))?;
                Ok(())
            }
            ForkResult::Child => {
                // Отсоединяемся от управляющего терминала, чтобы демон не умирал
                // при закрытии сессии и не hielt stdin/stdout родителя
                let _ = setsid();
                run_rainbow_daemon();
            }
        }
    }

    fn set_background_breath(&self, color: super::Color) -> Result<(), String> {
        let (r, g, b) = match color {
            Color::Name(name) => get_color_by_name(name).map_err(|e| e.to_string())?,
            Color::Rgb(r, g, b) => (r, g, b),
        };

        // Проверяем, не запущен ли уже демон
        if Path::new(PID_FILE).exists() {
            if let Ok(pid_str) = fs::read_to_string(PID_FILE) {
                if let Ok(pid) = pid_str.trim().parse::<u32>() {
                    if let Ok(output) = Command::new("kill").arg("-0").arg(pid.to_string()).output()
                    {
                        if output.status.success() {
                            return Err("Background daemon already running".to_string());
                        }
                    }
                }
            }
        }

        match unsafe { fork() }.map_err(|_| "Fork failed".to_string())? {
            ForkResult::Parent { child } => {
                let mut pid_file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(PID_FILE)
                    .map_err(|e| {
                        format!(
                            "Failed to create PID file (daemon may already be running): {}",
                            e
                        )
                    })?;
                writeln!(pid_file, "{}", child)
                    .map_err(|e| format!("Failed to write PID: {}", e))?;
                Ok(())
            }
            ForkResult::Child => {
                let _ = setsid();
                run_breath_daemon(r, g, b);
            }
        }
    }

    fn set_background_christmas(&self, on: bool) -> Result<(), String> {
        if !on {
            return self.stop_daemon();
        }

        // Проверяем, не запущен ли уже демон
        if Path::new(PID_FILE).exists() {
            if let Ok(pid_str) = fs::read_to_string(PID_FILE) {
                if let Ok(pid) = pid_str.trim().parse::<u32>() {
                    if let Ok(output) = Command::new("kill").arg("-0").arg(pid.to_string()).output()
                    {
                        if output.status.success() {
                            return Err("Background daemon already running".to_string());
                        }
                    }
                }
            }
        }

        match unsafe { fork() }.map_err(|_| "Fork failed".to_string())? {
            ForkResult::Parent { child } => {
                // Создаём PID-файл эксклюзивно (защита от гонки)
                let mut pid_file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(PID_FILE)
                    .map_err(|e| {
                        format!(
                            "Failed to create PID file (daemon may already be running): {}",
                            e
                        )
                    })?;
                writeln!(pid_file, "{}", child)
                    .map_err(|e| format!("Failed to write PID: {}", e))?;
                Ok(())
            }
            ForkResult::Child => {
                // Отсоединяемся от управляющего терминала, чтобы демон не умирал
                // при закрытии сессии и не hielt stdin/stdout родителя
                let _ = setsid();
                run_christmas_daemon();
            }
        }
    }

    fn set_background_listen_e131(&self, on: bool) -> Result<(), String> {
        if !on {
            return self.stop_daemon();
        }

        // Проверяем, не запущен ли уже демон
        if Path::new(PID_FILE).exists() {
            if let Ok(pid_str) = fs::read_to_string(PID_FILE) {
                if let Ok(pid) = pid_str.trim().parse::<u32>() {
                    if let Ok(output) = Command::new("kill").arg("-0").arg(pid.to_string()).output()
                    {
                        if output.status.success() {
                            return Err("Background daemon already running".to_string());
                        }
                    }
                }
            }
        }

        match unsafe { fork() }.map_err(|_| "Fork failed".to_string())? {
            ForkResult::Parent { child } => {
                // Создаём PID-файл эксклюзивно (защита от гонки)
                let mut pid_file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(PID_FILE)
                    .map_err(|e| {
                        format!(
                            "Failed to create PID file (daemon may already be running): {}",
                            e
                        )
                    })?;
                writeln!(pid_file, "{}", child)
                    .map_err(|e| format!("Failed to write PID: {}", e))?;
                Ok(())
            }
            ForkResult::Child => {
                // Отсоединяемся от управляющего терминала, чтобы демон не умирал
                // при закрытии сессии и не hielt stdin/stdout родителя
                let _ = setsid();
                let _ = run_e131_server("127.0.0.1:5568", |r, g, b| {
                    let _ = fs::write(LED, format!("{} {} {}", r, g, b));
                });
                std::process::exit(0);
            }
        }
    }

    fn set_stop(&self) -> Result<(), String> {
        self.stop_daemon()
    }
}

impl KeyboardController {
    fn stop_daemon(&self) -> Result<(), String> {
        if !Path::new(PID_FILE).exists() {
            return Err("No daemon running".to_string());
        }

        let pid_str =
            fs::read_to_string(PID_FILE).map_err(|e| format!("Failed to read PID file: {}", e))?;
        let pid = pid_str
            .trim()
            .parse::<u32>()
            .map_err(|_| "Invalid PID file".to_string())?;

        // Проверяем, жив ли процесс, перед отправкой сигнала
        let check = Command::new("kill").arg("-0").arg(pid.to_string()).output();
        if let Ok(output) = check {
            if !output.status.success() {
                // Процесс уже мёртв — просто чистим PID-файл
                let _ = fs::remove_file(PID_FILE);
                return Err("No daemon running".to_string());
            }
        }

        Command::new("kill")
            .arg(pid.to_string())
            .output()
            .map_err(|e| format!("Failed to kill daemon: {}", e))?;

        fs::remove_file(PID_FILE).ok();
        println!("✓ Daemon stopped");
        Ok(())
    }
}

fn run_rainbow_daemon() -> ! {
    let mut hue = 0.0;
    loop {
        let (r, g, b) = hsv_to_rgb(hue, 1.0, 1.0);
        let color_str = format!("{} {} {}", r, g, b);

        hue += 0.002;
        if hue >= 1.0 {
            hue = 0.0;
        }

        if fs::write(LED, &color_str).is_err() {
            break;
        }

        sleep(Duration::from_millis(16));
    }
    std::process::exit(0);
}

/// Фоновый демон дыхания: плавно меняет яркость базового цвета по синусу.
fn run_breath_daemon(base_r: u8, base_g: u8, base_b: u8) -> ! {
    let start_time = std::time::Instant::now();
    loop {
        let elapsed = start_time.elapsed().as_secs_f32();
        let phase = (f32::sin(elapsed * 2.0) + 1.0) / 2.0;

        let r = (base_r as f32 * phase).round() as u8;
        let g = (base_g as f32 * phase).round() as u8;
        let b = (base_b as f32 * phase).round() as u8;

        if fs::write(LED, format!("{} {} {}", r, g, b)).is_err() {
            break;
        }

        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    std::process::exit(0);
}

fn run_christmas_daemon() -> ! {
    let start_time = std::time::Instant::now();
    loop {
        let elapsed = start_time.elapsed().as_secs_f32();
        // Значение phase плавно меняется от 0.0 до 1.0
        let phase = (f32::sin(elapsed * 2.5) + 1.0) / 2.0;

        // Красный канал всегда на максимуме (есть и в белом, и в красном)
        let r = 255;
        // Зеленый и синий меняются от 255 (белый) до 0 (чистый красный)
        let gb = (255.0 * phase).round() as u8;

        if fs::write(LED, format!("{} {} {}", r, gb, gb)).is_err() {
            break;
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    std::process::exit(0);
}

fn run_e131_server<F>(bind_addr: &str, mut apply_color: F) -> io::Result<()>
where
    F: FnMut(u8, u8, u8),
{
    let socket = UdpSocket::bind(bind_addr)?;
    // Стандартный максимальный размер пакета E1.31 — 638 байт
    let mut buf = [0u8; 640];
    let mut last_rgb: Option<(u8, u8, u8)> = None;

    loop {
        // Блокирующее чтение: поток спит и не грузит CPU, пока не придет пакет
        let (len, _addr) = socket.recv_from(&mut buf)?;

        // Проверяем, что пакет достаточно длинный и это действительно E1.31
        if len >= 129
            && &buf[4..16] == E131_HEADER_ID
            && &buf[18..22] == &[0, 0, 0, 4]
            && buf[125] == 0
        {
            let r = buf[126];
            let g = buf[127];
            let b = buf[128];
            let current_rgb = (r, g, b);

            // Обновляем подсветку только если цвет реально изменился
            if last_rgb != Some(current_rgb) {
                apply_color(r, g, b);
                last_rgb = Some(current_rgb);
            }
        }
    }
}

pub fn init_backend() -> Result<KeyboardController, String> {
    println!("Checking Tuxedo Driver...");

    if !Path::new(LED).exists() {
        return Err("❌ Backlight control file not found.\n\
             Install Tuxedo Linux Driver or check if /sys paths are accessible"
            .to_string());
    }

    println!("Tuxedo Driver detected");
    Ok(KeyboardController)
}
