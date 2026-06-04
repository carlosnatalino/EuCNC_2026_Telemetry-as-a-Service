//! Generated protobuf code re-exports

pub mod gnmi {
    tonic::include_proto!("gnmi");
}

pub mod taas {
    tonic::include_proto!("taas");
}

// Convenience re-exports for gNMI types
pub use gnmi::{
    Encoding, GetRequest, GetResponse, Notification, Path, PathElem, TypedValue, Update,
    g_nmi_client::GNmiClient,
    g_nmi_server::{GNmi, GNmiServer},
};

// Convenience re-exports for TAAS types
pub use taas::{
    SendResponse, TelemetryData,
    taas_client::TaasClient,
    taas_server::{Taas, TaasServer},
};
