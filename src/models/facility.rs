use serde::{Deserialize, Serialize};

/// Facility model matching the JSON schema.
/// All fields are optional for flexibility with incomplete data.
#[allow(non_snake_case)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Facility {
    pub facility__uid: Option<String>,
    pub facility__name: Option<String>,
    pub facility__nickname: Option<String>,
    pub facility__sort_code: Option<String>,
    pub facility__phone: Option<String>,
    pub facility__email: Option<String>,
    pub facility__external_reference_id: Option<String>,
    pub facility__monitor_message: Option<String>,
    pub facility__number_of_doors: Option<i32>,
    pub facility__photo_doors_processing_time: Option<i32>,
    pub facility__photo_bunkers_processing_time: Option<i32>,
    pub facility__photo_loads_processing_time: Option<i32>,
    pub facility__notes: Option<String>,
    pub facility__address: Option<String>,
    pub facility__city: Option<String>,
    pub facility__postal_code: Option<String>,
    pub facility__country: Option<String>,
    pub facility__address_notes: Option<String>,
    pub facility__language: Option<String>,
    pub facility__telephone: Option<String>,
    pub facility__street_address: Option<String>,
    pub facility__zip_code: Option<String>,
    pub facility__region: Option<String>,
    pub facility__door_count: Option<i32>,
    pub facility__grid_width: Option<i32>,
    pub facility__grid_depth: Option<i32>,
    pub facility__rules_item_size_limit: Option<i32>,
    pub facility__rules_waste_item_size_check: Option<bool>,
    pub facility__rules_waste_item_rule_check: Option<bool>,
    pub facility__rules_singular_delivery_check: Option<bool>,
    pub facility__contaminant_history_detail_report: Option<bool>,
    pub facility__run_shipment_waste_composition: Option<bool>,
    pub client__uid: Option<String>,
    pub facility__created_at: Option<String>,
    pub facility__updated_at: Option<String>,
}

impl Facility {
    /// Convert from MongoDB BSON document.
    pub fn from_document(doc: &mongodb::bson::Document) -> Result<Self, mongodb::bson::de::Error> {
        mongodb::bson::from_document(doc.clone())
    }

    /// Convert to MongoDB BSON document.
    pub fn to_document(&self) -> Result<mongodb::bson::Document, mongodb::bson::ser::Error> {
        mongodb::bson::to_document(self)
    }
}

impl Default for Facility {
    fn default() -> Self {
        Self {
            facility__uid: None,
            facility__name: None,
            facility__nickname: None,
            facility__sort_code: None,
            facility__phone: None,
            facility__email: None,
            facility__external_reference_id: None,
            facility__monitor_message: None,
            facility__number_of_doors: None,
            facility__photo_doors_processing_time: None,
            facility__photo_bunkers_processing_time: None,
            facility__photo_loads_processing_time: None,
            facility__notes: None,
            facility__address: None,
            facility__city: None,
            facility__postal_code: None,
            facility__country: None,
            facility__address_notes: None,
            facility__language: None,
            facility__telephone: None,
            facility__street_address: None,
            facility__zip_code: None,
            facility__region: None,
            facility__door_count: None,
            facility__grid_width: None,
            facility__grid_depth: None,
            facility__rules_item_size_limit: None,
            facility__rules_waste_item_size_check: None,
            facility__rules_waste_item_rule_check: None,
            facility__rules_singular_delivery_check: None,
            facility__contaminant_history_detail_report: None,
            facility__run_shipment_waste_composition: None,
            client__uid: None,
            facility__created_at: None,
            facility__updated_at: None,
        }
    }
}
