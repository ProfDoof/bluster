use futures::lock::Mutex;
use std::collections::HashSet;
use std::sync::Arc;
use uuid::Uuid;

pub struct Gatt {
    profiles: Vec<Profile>,
}

pub struct Profile {
    services: Vec<Arc<Mutex<Service>>>,
}

pub enum ServiceType {
    Primary,
    Secondary,
}

pub struct Service {
    id: Uuid,
    service_type: ServiceType,
    includes: Vec<Arc<Mutex<Service>>>,
    characteristics: Vec<Characteristic>,
}

pub struct Characteristic {
    id: Uuid,
    properties: Properties,
    value: Vec<u8>,
    descriptors: HashSet<Descriptor>,
}

pub struct Properties {}

pub struct Descriptor {}
