use std::collections::HashMap;

use zbus::{proxy, zvariant, Result};


/// The client/proxy implementation of `com.canonical.dbusmenu` dbus.
/// See [`DBusMenuProperties`] for the full properties documentation.
/// 
/// [`DBusMenuProperties`]: crate::models::dbusmenu::property_struct::DBusMenuProperties
#[proxy(interface = "com.canonical.dbusmenu", assume_defaults = true)]
pub trait DBusMenu {
    /// This is called by the applet to notify the application that it is about to show the menu under the specified item.
    /// Input:
    /// - `id`: Which menu item represents the parent of the item about to be shown.
    /// Output:
    /// - `need_update`: Whether this `about_to_show` event should result in the menu being updated.
    fn about_to_show(&self, id: i32) -> Result<bool>;

    /// This is called by the applet to notify the application an event happened on a menu item.
    /// 
    /// Inputs:
    /// - `id`: The id of the item which received the event.
    /// - `event_id`: The type of event. It can be one of the following: `clicked`, `hovered`, or vendor specific prefixed with `x-<vendor>-`.
    /// - `data`: Event-specific data.
    /// - `timestamp`: The time that the event occured if available or the time the message was sent if not.
    fn event(
        &self,
        id: i32,
        event_id: &str,
        data: &zvariant::Value<'_>,
        timestamp: u32,
    ) -> Result<()>;

    /// Returns the list of items which are children of `parent_id`.
    /// 
    /// # Inputs:
    /// - `ids`: A list of ids that we should finding the properties on. If the list is empty, all menu items should be sent.
    /// - `property_names`: The list of item properties we are interested in. If there are no entries in the list, all of the properties will be sent.
    /// 
    /// # Outputs:
    /// - `a(ia{sv})`: An array of property values.
    ///     An item in this area is represented as a struct following this format:
    ///     - `id`: unsigned, the item id.
    ///     - `properties`: map(string to variant), the requested item properties.
    /// 
    /// FIXME: id is signed though.
    fn get_group_properties(
        &self,
        ids: &[i32],
        property_names: &[&str],
    ) -> Result<
        Vec<(
            i32,
            HashMap<String, zvariant::OwnedValue>,
        )>,
    >;

    /// Provides the layout and properties that are attached to the entries
    /// that are in the layout.  It only gives the items that are children
    /// of the item that is specified in `parent_id`.  It will return all of the
    /// properties or specific ones depending of the value in `property_names`.
    ///
    /// The format is recursive, where the second 'v' is in the same format
    /// as the original 'a(ia{sv}av)'.  Its content depends on the value
    /// of `recursion_depth` arg.
    ///
    /// # Inputs:
    /// - `parent_id`: The ID of the parent node for the layout. For grabbing the layout from the root node use zero.
    /// - `recursion_depth`: The amount of levels of recursion to use. This affects the content of the second variant array.
    ///     - `-1`: Deliver all the items under the `parent_id`
    ///     - `0`: No recursion, the array will be empty.
    ///     - `n`: Array will contains items up to `n` level depth.
    /// 
    /// # Outputs:
    /// - `u`: The revision number of the layout. For matching with `layout_updated` signals.
    /// - `(ia{sv}av)`: The layout, as a recursive structure.
    fn get_layout(
        &self,
        parent_id: i32,
        recursion_depth: i32,
        property_names: &[&str],
    ) -> Result<(
        u32,
        (
            i32,
            HashMap<String, zvariant::OwnedValue>,
            Vec<zvariant::OwnedValue>,
        ),
    )>;

    /// Get a signal property on a single item.
    /// This is not useful if you're going to implement this interface, it should only be used if you're debugging via a commandline tool.
    /// 
    /// # Inputs:
    /// - `id`: The id of the item which received the event.
    /// - `name`: The name of the property to get
    /// 
    /// # Output:
    /// - `v`: The value of the property.
    fn get_property(&self, id: i32, name: &str) -> Result<zvariant::OwnedValue>;

    /// The server is requesting that all clients displaying this menu open it to the user. This would be for the things like hotkeys that when the user presses them the menu should open and display itself to the user.
    /// 
    /// # Outputs:
    /// - `id`: ID of the menu that should be activated
    /// - `timestamp`: The time that the event occured.
    #[zbus(signal)]
    fn item_activation_requested(&self, id: i32, timestamp: u32) -> Result<()>;

    /// Triggered when there are lots of property updates across many items so they all get grouped into a single dbus message. The format is the ID of the item with a hashtable of names and values for those properties.
    #[zbus(signal)]
    fn items_properties_updated(
        &self,
        updated_props: Vec<(
            i32,
            HashMap<&str, zvariant::Value<'_>>,
        )>,
        removed_props: Vec<(i32, Vec<&str>)>,
    ) -> Result<()>;

    /// Triggered by the application to notify display of a layout update, up to revision.
    /// Outputs:
    /// - `revision`: The revision of the layout that we're currently on.
    /// - `parent`: If the layout update is only of a subtree, this is the parent item for the entries that have changed. It is `0 (zero)` if the whole layout should be considered invalid.
    #[zbus(signal)]
    fn layout_updated(&self, revision: u32, parent: i32) -> Result<()>;

    /// Tells if the menus are in a normal state or they believe that they
    /// could use some attention.  Cases for showing them would be if help
    /// were referring to them or they accessors were being highlighted.
    /// This property can have two values: "normal" in almost all cases and
    /// "notice" when they should have a higher priority to be shown.
    #[zbus(property)]
    fn status(&self) -> Result<String>;

    /// Provides the version of the DBusmenu API that this API is
    /// implementing.
    #[zbus(property)]
    fn version(&self) -> Result<u32>;
}
