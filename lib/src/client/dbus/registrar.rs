use zbus::{proxy, zvariant, Result};

/// The proxy/client implementation of the appmenu registrar.
/// The actual menus are transported using the dbusmenu protocol which is available here: [`dbusmenu`].
/// 
/// # For interface:
/// An interface to register a menu from an application's window to be displayed in another window. This manages that association between XWindow WINDOW IDs and the dbus address and object that provides the menu using the dbusmenu dbus interface.
/// 
/// [`dbusmenu`]: crate::models::dbusmenu
#[proxy(interface = "com.canonical.AppMenu.Registrar", assume_defaults = true)]
pub trait AppMenuRegistrar {
    /// Gets the registered menu for a given window ID.
    /// 
    /// # Inputs:
    /// - `window_id`: The XWindow ID of the window to get.
    /// 
    /// # Outputs:
    /// - `service as s`: The address of the connection on DBus, `:1.23` or `org.example.service` for example.
    /// - `menu_object_path as o`: The path to the object which implements the `com.canonical.dbusmenu` interface.
    fn get_menu_for_window(
        &self,
        window_id: u32,
    ) -> Result<(String, zvariant::OwnedObjectPath)>;

    /// Gets the information on all menus that the registrar knows about.  This
    /// is useful for debugging or bringing up a new renderer.
    /// 
    /// # Outputs:
    /// -`menus as a(uso)`: An array of structures containing the same parameters as `get_menu_for_window`, Window ID, Service and ObjectPath.
    fn get_menus(&self) -> Result<Vec<(u32, String, zvariant::OwnedObjectPath)>>;

    /// Associates a dbusmenu with a window.
    /// 
    /// Note: This method assumes that the connection from the caller is the DBus connection to use for the object. Applications that use multiple DBus connections will need to ensure this method is called with the same connection that implements the object.
    /// 
    /// # Inputs:
    /// - `window_id`: The XWindow ID of the window.
    /// - `menu_object_path`: The object on the dbus interface implementing the dbusmenu interface.
    fn register_window(
        &self,
        window_id: u32,
        menu_object_path: &zvariant::ObjectPath<'_>,
    ) -> Result<()>;

    /// A method to allow removing a window from the database. Windows will be also be removed when the client drops off DBus so this is not required. It is polite though. And important for testing.
    /// 
    /// # Input:
    /// - `window_id`: The XWindow ID of the window.
    fn unregister_window(&self, window_id: u32) -> Result<()>;

    /// Signals when the registrar gets a new menu registered
    /// 
    /// # Inputs:
    /// - `window_id`: The XWindow ID of the window.
    /// - `service`: The address of the connection on DBus.
    /// - `menu_object_path`: The path to the object which implements the `com.canonical.dbusmenu` interface.
    #[zbus(signal)]
    fn window_registered(
        &self,
        window_id: u32,
        service: &str,
        menu_object_path: zvariant::ObjectPath<'_>,
    ) -> Result<()>;

    /// Signals when the registrar removes a menu registration
    /// 
    /// # Inputs:
    /// - `window_id`: The XWindow ID of the window.
    #[zbus(signal)]
    fn window_unregistered(&self, window_id: u32) -> Result<()>;
}
