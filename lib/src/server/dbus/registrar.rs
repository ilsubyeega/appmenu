use zbus::{fdo, interface, object_server::SignalEmitter, zvariant::{self, OwnedObjectPath}};

pub struct AppMenuRegistrar;
#[interface(name = "com.canonical.AppMenu.Registrar")]
impl AppMenuRegistrar {
    #[zbus(out_args("service", "menuObjectPath"))]
    pub async fn get_menu_for_window(
        &self,
        windowId: u32,
    ) -> fdo::Result<(String, zvariant::OwnedObjectPath)> {
        println!("get_menu_for_window({windowId})");
        unimplemented!()
    }

    pub async fn get_menus(&self) -> fdo::Result<Vec<(u32, String, zvariant::OwnedObjectPath)>> {
        println!("get_menus()");
        unimplemented!()
    }


    pub async fn register_window(
        &self,
        windowId: u32,
        menuObjectPath: OwnedObjectPath,
    ) -> fdo::Result<()> {
        println!("register_window({windowId}, {menuObjectPath})");
        unimplemented!()
    }

    pub async fn unregister_window(&self, windowId: u32) -> fdo::Result<()> {
        println!("unregister_window({windowId})");
        unimplemented!()
    }

    #[zbus(signal)]
    pub async fn window_registered(
        ctxt: &SignalEmitter<'_>,
        windowId: u32,
        service: &str,
        menuObjectPath: zvariant::ObjectPath<'_>,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
   pub async fn window_unregistered(
       ctxt: &SignalEmitter<'_>,
       windowId: u32,
   ) -> zbus::Result<()>;
}
