//! Test payload generation for benchmarking

use crate::proto::{Notification, Path, PathElem, TypedValue, Update};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Generates test payloads of configurable size for benchmarking
pub struct PayloadGenerator {
    updates_per_notification: usize,
}

impl PayloadGenerator {
    pub fn new(updates_per_notification: usize) -> Self {
        Self {
            updates_per_notification,
        }
    }

    /// Generate a notification with the configured number of updates
    pub fn generate_notification(&self, sequence: u64) -> Notification {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as i64;

        let prefix = Path {
            origin: "openconfig".to_string(),
            elem: vec![PathElem {
                name: "interfaces".to_string(),
                key: HashMap::new(),
            }],
            ..Default::default()
        };

        let updates: Vec<Update> = (0..self.updates_per_notification)
            .map(|i| self.generate_update(sequence, i))
            .collect();

        Notification {
            timestamp,
            prefix: Some(prefix),
            update: updates,
            delete: vec![],
            atomic: false,
        }
    }

    fn generate_update(&self, sequence: u64, index: usize) -> Update {
        let mut keys = HashMap::new();
        keys.insert("name".to_string(), format!("eth{}", index));

        let path = Path {
            elem: vec![
                PathElem {
                    name: "interface".to_string(),
                    key: keys,
                },
                PathElem {
                    name: "state".to_string(),
                    key: HashMap::new(),
                },
                PathElem {
                    name: "counters".to_string(),
                    key: HashMap::new(),
                },
                PathElem {
                    name: "in-octets".to_string(),
                    key: HashMap::new(),
                },
            ],
            ..Default::default()
        };

        // Generate a realistic counter value
        let value = TypedValue {
            value: Some(crate::proto::gnmi::typed_value::Value::UintVal(
                sequence * 1000 + index as u64,
            )),
        };

        Update {
            path: Some(path),
            val: Some(value),
            duplicates: 0,
        }
    }
}
