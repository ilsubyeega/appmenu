use std::collections::HashMap;

use zbus::object_server::SignalEmitter;
use zbus::zvariant::{self, OwnedValue};
use zbus::{fdo, interface};

pub struct DBusMenu;

#[interface(name = "com.canonical.dbusmenu")]
impl DBusMenu {
    pub async fn about_to_show(&self, id: i32) -> fdo::Result<bool> {
        println!("about_to_show({id})");
        unimplemented!()
    }

    pub async fn event(
        &self,
        id: i32,
        eventId: &str,
        data: OwnedValue,
        timestamp: u32,
    ) -> fdo::Result<()> {
        println!("event({id}, {eventId}, {data:?}, {timestamp})");
        unimplemented!()
    }

    pub async fn get_group_properties(
        &self,
        ids: Vec<i32>,
        propertyNames: Vec<String>,
    ) -> fdo::Result<Vec<(i32, HashMap<String, OwnedValue>)>> {
        println!("get_group_properties({ids:?}, {propertyNames:?})");
        unimplemented!()
    }

    #[zbus(out_args("revision", "layout"))]
    pub async fn get_layout(
        &self,
        parentId: i32,
        recursionDepth: i32,
        propertyNames: Vec<String>,
    ) -> fdo::Result<(
        u32,
        (
            i32,
            HashMap<String, zvariant::OwnedValue>,
            Vec<zvariant::OwnedValue>,
        ),
    )> {
        println!("get_layout({parentId}, {recursionDepth}, {propertyNames:?})");
        unimplemented!()
    }

    pub async fn get_property(&self, id: i32, property: String) -> fdo::Result<OwnedValue> {
        println!("get_property({id}, {property})");
        unimplemented!()
    }

    #[zbus(signal)]
    pub async fn item_activation_requested(
        ctxt: &SignalEmitter<'_>,
        id: i32,
        timestamp: u32,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    pub async fn items_properties_updated(
        ctxt: &SignalEmitter<'_>,
        updatedProps: Vec<(i32, HashMap<String, OwnedValue>)>,
        removedProps: Vec<(i32, Vec<String>)>,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    pub async fn layout_updated(
        ctxt: &SignalEmitter<'_>,
        revision: u32,
        parentId: i32,
    ) -> zbus::Result<()>;

    #[zbus(property)]
    async fn status(&self) -> fdo::Result<String> {
        println!("status()");
        unimplemented!()
    }

    #[zbus(property)]
    async fn version(&self) -> fdo::Result<u32> {
        println!("version()");
        unimplemented!()
    }
}
