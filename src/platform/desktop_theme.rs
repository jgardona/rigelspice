//! The light or dark preference of the desktop (spec 008, FR-004).
//!
//! The window system does not report it on Linux, so it is asked from the XDG desktop portal,
//! which KDE, GNOME and other desktops provide, as the `color-scheme` setting of the
//! `org.freedesktop.appearance` namespace.

use eframe::egui::Theme;

/// Says which theme the desktop prefers.
pub trait DesktopTheme {
    /// What the desktop prefers now; `None` when it says nothing.
    fn theme(&self) -> Option<Theme>;
}

/// A desktop that says nothing, as where the window system reports the theme itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoDesktopTheme;

impl DesktopTheme for NoDesktopTheme {
    fn theme(&self) -> Option<Theme> {
        None
    }
}

#[cfg(target_os = "linux")]
pub use portal::PortalTheme;

#[cfg(target_os = "linux")]
mod portal {
    use std::sync::{Arc, Mutex, PoisonError, mpsc};
    use std::thread;
    use std::time::Duration;

    use eframe::egui::Theme;
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::{OwnedValue, Value};

    use super::DesktopTheme;

    const DESTINATION: &str = "org.freedesktop.portal.Desktop";
    const PATH: &str = "/org/freedesktop/portal/desktop";
    const INTERFACE: &str = "org.freedesktop.portal.Settings";
    const NAMESPACE: &str = "org.freedesktop.appearance";
    const KEY: &str = "color-scheme";

    /// How long the start of the application waits for the first answer, so that its first
    /// picture has the right theme.
    const FIRST_ANSWER: Duration = Duration::from_millis(500);

    /// The theme that a value of the setting asks for: 1 prefers dark and 2 light; anything
    /// else is no preference.
    fn preference(value: &Value<'_>) -> Option<Theme> {
        match value {
            Value::U32(1) => Some(Theme::Dark),
            Value::U32(2) => Some(Theme::Light),
            // The older method of the portal wraps the value in a second variant.
            Value::Value(inner) => preference(inner),
            _ => None,
        }
    }

    /// Reports the preference, and every change of it, for as long as the connection lasts.
    fn follow(connection: &Connection, mut report: impl FnMut(Option<Theme>)) -> zbus::Result<()> {
        let proxy = Proxy::new(connection, DESTINATION, PATH, INTERFACE)?;
        // Listening before asking, so that no change falls between the two.
        let changes =
            proxy.receive_signal_with_args("SettingChanged", &[(0, NAMESPACE), (1, KEY)])?;
        let request = (NAMESPACE, KEY);
        // `ReadOne` is newer; older portals only have `Read`.
        let current: zbus::Result<OwnedValue> = proxy
            .call("ReadOne", &request)
            .or_else(|_| proxy.call("Read", &request));
        // A portal that does not know the setting has no preference, for now.
        report(current.ok().and_then(|value| preference(&value)));
        for change in changes {
            let body = change.body();
            let (_, _, value): (String, String, Value<'_>) = body.deserialize()?;
            report(preference(&value));
        }
        Ok(())
    }

    /// The preference that the desktop portal reports, followed on a thread of its own.
    #[derive(Debug)]
    pub struct PortalTheme {
        theme: Arc<Mutex<Option<Theme>>>,
    }

    impl PortalTheme {
        /// Starts following the portal of the user's session. `wake` is called after each report,
        /// so that the application can show the change.
        ///
        /// Without a session bus or a portal the preference stays `None`.
        pub fn follow(wake: impl Fn() + Send + 'static) -> Self {
            Self::follow_connection(Connection::session, wake)
        }

        fn follow_connection(
            connect: impl FnOnce() -> zbus::Result<Connection> + Send + 'static,
            wake: impl Fn() + Send + 'static,
        ) -> Self {
            let theme = Arc::new(Mutex::new(None));
            let shared = Arc::clone(&theme);
            let (answered, first_answer) = mpsc::channel();
            let spawned = thread::Builder::new()
                .name("desktop theme".to_owned())
                .spawn(move || {
                    let result = connect().and_then(|connection| {
                        follow(&connection, |now| {
                            *shared.lock().unwrap_or_else(PoisonError::into_inner) = now;
                            // Nobody waits for the later answers.
                            let _ = answered.send(());
                            wake();
                        })
                    });
                    // Without a portal the desktop says nothing, and the theme stays as it is.
                    drop(result);
                });
            if spawned.is_ok() {
                // Ends at once when the thread gives up, since the channel then closes.
                let _ = first_answer.recv_timeout(FIRST_ANSWER);
            }
            Self { theme }
        }
    }

    impl DesktopTheme for PortalTheme {
        fn theme(&self) -> Option<Theme> {
            *self.theme.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    #[cfg(test)]
    mod tests {
        use std::os::unix::net::UnixStream;
        use std::sync::mpsc::Receiver;
        use std::time::Instant;

        use zbus::blocking::connection::Builder;

        use super::*;

        /// The portal as current desktops offer it.
        struct Portal(u32);

        #[zbus::interface(name = "org.freedesktop.portal.Settings")]
        impl Portal {
            #[zbus(name = "ReadOne")]
            fn read_one(&self, namespace: &str, key: &str) -> zbus::fdo::Result<OwnedValue> {
                assert_eq!((namespace, key), (NAMESPACE, KEY));
                Ok(OwnedValue::from(self.0))
            }
        }

        /// An older portal, which only has `Read` and wraps the value twice.
        struct OldPortal(u32);

        #[zbus::interface(name = "org.freedesktop.portal.Settings")]
        impl OldPortal {
            fn read(&self, _namespace: &str, _key: &str) -> zbus::fdo::Result<OwnedValue> {
                let twice = Value::Value(Box::new(Value::U32(self.0)));
                OwnedValue::try_from(twice).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))
            }
        }

        /// A connection to `portal` over a pair of sockets, with the portal's end of it.
        fn connected(portal: impl zbus::object_server::Interface) -> (Connection, Connection) {
            let (here, there) = UnixStream::pair().expect("a socket pair");
            let server = thread::spawn(move || {
                Builder::async_io_unix_stream(there)
                    .server(zbus::Guid::generate())
                    .and_then(|b| b.p2p().serve_at(PATH, portal))
                    .and_then(Builder::build)
                    .expect("serve")
            });
            let client = Builder::async_io_unix_stream(here)
                .p2p()
                .build()
                .expect("connect");
            (client, server.join().expect("the server thread"))
        }

        fn following(client: Connection) -> (PortalTheme, Receiver<()>) {
            let (woken, wakes) = mpsc::channel();
            let theme = PortalTheme::follow_connection(
                move || Ok(client),
                move || {
                    let _ = woken.send(());
                },
            );
            (theme, wakes)
        }

        fn change(server: &Connection, namespace: &str, scheme: u32) {
            server
                .emit_signal(
                    None::<&str>,
                    PATH,
                    INTERFACE,
                    "SettingChanged",
                    &(namespace, KEY, Value::U32(scheme)),
                )
                .expect("emit");
        }

        #[test]
        fn the_values_of_the_setting() {
            assert_eq!(preference(&Value::U32(0)), None);
            assert_eq!(preference(&Value::U32(1)), Some(Theme::Dark));
            assert_eq!(preference(&Value::U32(2)), Some(Theme::Light));
            assert_eq!(preference(&Value::U32(3)), None);
            assert_eq!(preference(&Value::from("dark")), None);
            let wrapped = Value::Value(Box::new(Value::U32(2)));
            assert_eq!(preference(&wrapped), Some(Theme::Light));
        }

        #[test]
        fn the_preference_is_read_at_the_start_and_follows_changes() {
            let (client, server) = connected(Portal(2));
            let (theme, wakes) = following(client);
            assert_eq!(theme.theme(), Some(Theme::Light), "already at the start");
            wakes.recv().expect("the first report");
            let wait = Duration::from_secs(10);
            // A setting of another namespace is not the one followed.
            change(&server, "org.example.other", 0);
            change(&server, NAMESPACE, 1);
            wakes.recv_timeout(wait).expect("a change");
            assert_eq!(theme.theme(), Some(Theme::Dark));
            change(&server, NAMESPACE, 0);
            wakes.recv_timeout(wait).expect("a change");
            assert_eq!(theme.theme(), None);
        }

        #[test]
        fn an_older_portal_is_understood() {
            let (client, _server) = connected(OldPortal(1));
            let (theme, _wakes) = following(client);
            assert_eq!(theme.theme(), Some(Theme::Dark));
        }

        #[test]
        fn without_a_bus_there_is_no_preference_and_no_wait() {
            let start = Instant::now();
            let theme = PortalTheme::follow_connection(
                || Err(zbus::Error::Unsupported),
                || panic!("nothing to report"),
            );
            assert_eq!(theme.theme(), None);
            assert!(start.elapsed() < FIRST_ANSWER);
        }
    }
}
