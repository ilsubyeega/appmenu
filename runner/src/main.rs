use std::future::pending;

use appmenu::server::dbus::{dbusmenu::DBusMenu, registrar::AppMenuRegistrar};
use zbus::conn::Builder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dbusmenu = DBusMenu;
    let registrar = AppMenuRegistrar;

    let conn = Builder::session()?
        .name("win.mashiro.appmenu")?
        .serve_at("/MenuBar", dbusmenu)?
        .build()
        .await?;

    let conn2 = Builder::session()?
        .name("com.canonical.AppMenu.Registrar")?
        .serve_at("/com/canonical/AppMenu/Registrar", registrar)?
        .build()
        .await?;

    pending::<()>().await;

    Ok(())
}
