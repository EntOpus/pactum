use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Common event envelope used by all platform services.
/// Published to NATS JetStream for consumption by Nuntius
/// and any other interested consumers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformEvent {
    pub event_id: Uuid,
    pub event_type: String,
    pub source: String,
    pub timestamp: DateTime<Utc>,
    pub subject_id: String,
    pub resource: EventResource,
    pub metadata: serde_json::Value,
    pub access: Option<EventAccess>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventResource {
    pub resource_type: String,
    pub resource_id: String,
    pub resource_name: Option<String>,
    pub resource_url: Option<String>,
}

/// Optional access control for event-level visibility.
/// When present, Nuntius checks this against the subscription
/// owner's Keto permissions before dispatching.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventAccess {
    pub namespace: String,
    pub object: String,
    pub relation: String,
}

impl PlatformEvent {
    pub fn new(
        event_type: &str,
        subject_id: &str,
        resource: EventResource,
        metadata: serde_json::Value,
        access: Option<EventAccess>,
    ) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            event_type: event_type.to_string(),
            source: "pactum".to_string(),
            timestamp: Utc::now(),
            subject_id: subject_id.to_string(),
            resource,
            metadata,
            access,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_resource() -> EventResource {
        EventResource {
            resource_type: "license".to_string(),
            resource_id: "abc-123".to_string(),
            resource_name: Some("Test EULA".to_string()),
            resource_url: None,
        }
    }

    #[test]
    fn test_platform_event_new() {
        let event = PlatformEvent::new(
            "pactum.license.created",
            "user-1",
            sample_resource(),
            serde_json::json!({"key": "value"}),
            None,
        );
        assert_eq!(event.event_type, "pactum.license.created");
        assert_eq!(event.source, "pactum");
        assert_eq!(event.subject_id, "user-1");
        assert!(!event.event_id.is_nil());
        assert!(event.access.is_none());
    }

    #[test]
    fn test_platform_event_with_access() {
        let access = EventAccess {
            namespace: "license".to_string(),
            object: "*".to_string(),
            relation: "manage".to_string(),
        };
        let event = PlatformEvent::new(
            "pactum.license.created",
            "user-1",
            sample_resource(),
            serde_json::json!({}),
            Some(access),
        );
        assert!(event.access.is_some());
        let a = event.access.unwrap();
        assert_eq!(a.namespace, "license");
        assert_eq!(a.relation, "manage");
    }

    #[test]
    fn test_unique_event_ids() {
        let e1 = PlatformEvent::new("t", "s", sample_resource(), serde_json::json!({}), None);
        let e2 = PlatformEvent::new("t", "s", sample_resource(), serde_json::json!({}), None);
        assert_ne!(e1.event_id, e2.event_id);
    }

    #[test]
    fn test_platform_event_serde_roundtrip() {
        let event = PlatformEvent::new(
            "pactum.consent.accepted",
            "user-42",
            EventResource {
                resource_type: "acceptance".to_string(),
                resource_id: Uuid::new_v4().to_string(),
                resource_name: Some("test-eula".to_string()),
                resource_url: None,
            },
            serde_json::json!({"license_slug": "test-eula", "version": "1.0"}),
            None,
        );
        let json = serde_json::to_string(&event).unwrap();
        let deserialized: PlatformEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.event_id, event.event_id);
        assert_eq!(deserialized.event_type, event.event_type);
        assert_eq!(deserialized.source, event.source);
        assert_eq!(deserialized.subject_id, event.subject_id);
        assert_eq!(deserialized.resource.resource_type, event.resource.resource_type);
    }

    #[test]
    fn test_event_resource_optional_fields() {
        let r = EventResource {
            resource_type: "license".to_string(),
            resource_id: "id".to_string(),
            resource_name: None,
            resource_url: None,
        };
        let json = serde_json::to_string(&r).unwrap();
        let deserialized: EventResource = serde_json::from_str(&json).unwrap();
        assert!(deserialized.resource_name.is_none());
        assert!(deserialized.resource_url.is_none());
    }
}
