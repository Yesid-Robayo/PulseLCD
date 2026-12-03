//! Log en `%APPDATA%\PulseLCD\pulselcd.log`. Cada línea lleva hora, proceso y nivel, y se escribe al disco al momento.
//! Si pasa de `MAX_BYTES`, se rota. Todo mensaje pasa por `redact::clean` antes de escribirse, también los fallos
//! inesperados y sus rutas: el log sale sin carpetas de usuario, sin el nombre de usuario de Windows ni el del PC,
//! sin IP y sin la ubicación del clima, aunque alguien lo pegue tal cual en Discord.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use crate::redact;

const MAX_BYTES: u64 = 512 * 1024;

/// Copia limpia que se adjunta al reporte de Discord, junto al log.
const REPORT_FILE: &str = "pulselcd-report.log";
const OLD_FILE: &str = "pulselcd.old.log";

static ROLE: OnceLock<&'static str> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());

/// Prepara el log para este proceso (`"agente"`, `"ventana"` o `"sensores"`) y escribe la cabecera.
pub fn init(role: &'static str) {
    let _ = ROLE.set(role);
    redact::init();
    info(&format!("PulseLCD {} arrancando ({role}), Windows {}, CPU {}", crate::VERSION, windows_build(), cpu_name()));
}

const WINDOWS_KEY: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";

/// Versión de Windows desde el registro (p. ej. "25H2 build 26300"); "?" si no se puede leer.
fn windows_build() -> String {
    let build = machine_string(WINDOWS_KEY, "CurrentBuild").unwrap_or_else(|| "?".into());
    let display = machine_string(WINDOWS_KEY, "DisplayVersion").unwrap_or_default();
    format!("{display} build {build}").trim().to_string()
}

/// Modelo de la CPU: la temperatura depende de él (RyzenSMU solo vale para AMD). "?" si no se puede leer.
fn cpu_name() -> String {
    machine_string("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString")
        .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_else(|| "?".into())
}

/// Cadena de `HKEY_LOCAL_MACHINE`.
fn machine_string(key: &str, name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (key, name) = (wide(key), wide(name));
    let mut buf = [0u16; 256];
    let mut size = size_of_val(&buf) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if r != 0 {
        return None;
    }
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    buf.get(..len).map(String::from_utf16_lossy)
}

fn write(level: &str, msg: &str) {
    // sin `init` no se escribe: ni las pruebas ni los procesos elevados deben tocar el archivo del usuario
    let Some(role) = ROLE.get() else { return };
    // se limpia fuera del cerrojo: si la limpieza fallara, el aviso del fallo también tiene que poder escribirse
    let msg = redact::clean(msg);
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let line = format!("{} [{role}] {level:5} {msg}\r\n", crate::clock::now().stamp());
    let path = crate::paths::log_file();
    // el agente puede pasar semanas sin reiniciarse: el tamaño se mira en cada línea, no al arrancar
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, path.with_file_name(OLD_FILE));
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
    #[cfg(debug_assertions)]
    eprint!("{line}");
}

pub fn info(msg: &str) {
    write("INFO", msg);
}

pub fn warn(msg: &str) {
    write("AVISO", msg);
}

pub fn error(msg: &str) {
    write("ERROR", msg);
}

/// Prepara `pulselcd-report.log`: el log anterior y el actual, con cada línea limpia otra vez. Así
/// tampoco salen datos de las líneas que escribió una versión que aún no limpiaba. Devuelve su ruta.
pub fn report_copy() -> std::io::Result<PathBuf> {
    let path = crate::paths::log_file();
    let text = {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut text = String::new();
        for file in [path.with_file_name(OLD_FILE), path.clone()] {
            if let Ok(bytes) = std::fs::read(&file) {
                text.push_str(&clean_lines(&String::from_utf8_lossy(&bytes)));
            }
        }
        text
    };
    let report = path.with_file_name(REPORT_FILE);
    std::fs::write(&report, text)?;
    Ok(report)
}

/// Limpia un texto línea a línea, con el mismo `redact::clean` que el log.
fn clean_lines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        out.push_str(&redact::clean(line));
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_lines_go_through_the_same_cleaning() {
        let old = "2026-11-02 10:00:00.000 [ventana] AVISO no se pudo copiar C:\\Users\\maria\\Pictures\\fondo.png\r\n\
                   2026-11-02 10:00:01.000 [agente] INFO  repintado en 2401 ms\n";
        assert_eq!(
            clean_lines(old),
            "2026-11-02 10:00:00.000 [ventana] AVISO no se pudo copiar C:\\Users\\<user>\\Pictures\\fondo.png\r\n\
             2026-11-02 10:00:01.000 [agente] INFO  repintado en 2401 ms\r\n"
        );
    }

    #[test]
    fn header_reads_windows_and_cpu() {
        assert!(windows_build().contains("build"));
        assert!(!cpu_name().is_empty());
    }
}
