use serde::{Deserialize, Serialize};

/// A waste management facility.
///
/// Represents a physical location where waste is processed, stored, or transferred.
/// All fields are optional to handle incomplete data from various sources.
///
/// # Field Naming Convention
///
/// Fields use double underscores (`__`) to match the MongoDB schema structure,
/// allowing seamless serialization/deserialization with the database.
///
/// # Examples
///
/// ```
/// use mcp_contaminants::Facility;
///
/// let facility = Facility {
///     facility__uid: Some("fac-001".to_string()),
///     facility__name: Some("North Valley Waste Facility".to_string()),
///     facility__number_of_doors: Some(12),
///     ..Default::default()
/// };
/// ```
#[allow(non_snake_case)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Facility {
    /// Unique identifier for the facility.
    pub facility__uid: Option<String>,
    /// Full name of the facility.
    pub facility__name: Option<String>,
    /// Short nickname for display purposes.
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
    /// Converts a MongoDB BSON document into a [`Facility`] instance.
    ///
    /// # Arguments
    ///
    /// * `doc` - A reference to a BSON document from MongoDB.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Facility)` on success, or an error if deserialization fails.
    ///
    /// # Errors
    ///
    /// Returns an error if the document structure does not match the `Facility` schema
    /// or required BSON types cannot be converted to Rust types.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mongodb::bson::doc;
    /// use mcp_contaminants::Facility;
    ///
    /// # fn example() -> Result<(), mongodb::bson::de::Error> {
    /// let doc = doc! {
    ///     "facility__uid": "fac-001",
    ///     "facility__name": "Test Facility"
    /// };
    /// let facility = Facility::from_document(&doc)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_document(doc: &mongodb::bson::Document) -> Result<Self, mongodb::bson::de::Error> {
        mongodb::bson::from_document(doc.clone())
    }

    /// Converts this facility into a MongoDB BSON document.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Document)` on success, or an error if serialization fails.
    ///
    /// # Errors
    ///
    /// Returns an error if any field cannot be serialized to BSON.
    ///
    /// # Examples
    ///
    /// ```
    /// use mcp_contaminants::Facility;
    ///
    /// let facility = Facility {
    ///     facility__uid: Some("fac-001".to_string()),
    ///     ..Default::default()
    /// };
    /// let doc = facility.to_document().unwrap();
    /// assert_eq!(doc.get_str("facility__uid").unwrap(), "fac-001");
    /// ```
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
