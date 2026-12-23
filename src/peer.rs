//! D-Bus sin bus, para Windows y macOS: la ventana se conecta al daemon por un socket en la carpeta de moka.
use crate::bus::{self, MokaProxy};
use crate::lang::tr;
use std::error::Error;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::{fs, io, thread};
#[cfg(windows)]
use uds_windows::{UnixListener, UnixStream};
use zbus::blocking::{MessageIterator, connection::Builder};

#[cfg(not(target_os = "linux"))]
pub const SOCKET: &str = "socket";

pub fn connect(socket: &Path) -> Result<MokaProxy<'static>, Box<dyn Error>> {
    let connection = Builder::async_io_unix_stream(UnixStream::connect(socket)?).p2p().build()?;
    Ok(MokaProxy::new(&connection)?)
}

/// Atiende en segundo plano. Quien llama es el único daemon, así que un socket que ya exista es de uno muerto.
pub fn listen<S: zbus::object_server::Interface + Clone>(socket: &Path, service: S) -> io::Result<()> {
    match fs::remove_file(socket) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let listener = UnixListener::bind(socket)?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let service = service.clone();
            thread::spawn(move || {
                if let Err(e) = serve(stream, service) {
                    eprintln!("moka: {}: {e}", tr("the connection to the window failed", "falló la conexión con la ventana"));
                }
            });
        }
    });
    Ok(())
}

fn serve(stream: UnixStream, service: impl zbus::object_server::Interface) -> zbus::Result<()> {
    let builder = Builder::async_io_unix_stream(stream).server(zbus::Guid::generate())?.p2p();
    let connection = builder.serve_at(bus::PATH, service)?.build()?;
    // La conexión vive hasta que la ventana la cierra.
    MessageIterator::from(&connection).take_while(Result::is_ok).for_each(drop);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct Fake;

    #[zbus::interface(name = "lab.moka.Moka")]
    impl Fake {
        fn timed(&self, minutes: u32) -> zbus::fdo::Result<()> {
            if minutes == 0 { Err(zbus::fdo::Error::InvalidArgs("cero".into())) } else { Ok(()) }
        }

        fn status(&self) -> bus::RawStatus {
            ("always".into(), 0, true, String::new(), false)
        }
    }

    #[test]
    fn the_window_talks_to_the_daemon_without_a_bus() {
        let socket = std::env::temp_dir().join(format!("moka-{}", std::process::id()));
        fs::write(&socket, "de un daemon muerto").unwrap();
        listen(&socket, Fake).unwrap();
        for _ in 0..2 {
            let moka = connect(&socket).unwrap();
            assert_eq!(bus::unpack(moka.status().unwrap()).mode, bus::Mode::Always);
            assert!(moka.timed(5).is_ok());
            assert!(moka.timed(0).unwrap_err().to_string().contains("cero"));
        }
        fs::remove_file(&socket).unwrap();
    }
}
