use serde::{Deserialize, Serialize};

/// A contaminant record detected at a waste facility.
///
/// Represents a single contaminant (e.g., misplaced item in a waste stream) with
/// analysis metadata, facility reference, and optional verification fields. All fields
/// are optional to handle incomplete data. Contaminants are linked to facilities via
/// `facility__uid`.
///
/// # Field Naming Convention
///
/// Fields use double underscores (`__`) to match the MongoDB schema (e.g. `contaminant__uid`,
/// `facility__uid`, `analysis__material`).
///
/// # Examples
///
/// ```
/// use mcp_contaminants::Contaminant;
///
/// let contaminant = Contaminant {
///     contaminant__uid: Some("cont-001".to_string()),
///     facility__uid: Some("fac-001".to_string()),
///     wasteitem__friendly_name: Some("Plastic bag".to_string()),
///     ..Default::default()
/// };
/// ```
#[allow(non_snake_case)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contaminant {
    /// Unique identifier for the contaminant.
    pub contaminant__uid: Option<String>,
    pub contaminant__is_verified: Option<String>,
    pub contaminant__is_correct: Option<String>,
    pub contaminant__is_gpt_verified: Option<String>,
    pub contaminant__is_hidden: Option<String>,
    pub contaminant__reason: Option<String>,
    pub contaminant__notes: Option<String>,
    pub analysis__local_notes: Option<String>,
    pub analysis__notes: Option<String>,
    pub mask__gcp_image_path: Option<String>,
    pub mask__gcp_highlight_image_path: Option<String>,
    pub contaminant__waste_item_uid: Option<String>,
    pub wasteitem__friendly_name: Option<String>,
    pub wasteitem__local_friendly_name: Option<String>,
    pub analysis__estimated_size: Option<String>,
    pub analysis__material: Option<String>,
    pub analysis__local_material: Option<String>,
    pub bunker__gate_number: Option<String>,
    pub shipment__entry_timestamp: Option<String>,
    pub shipment__license_plate: Option<String>,
    pub photo__captured_datetime: Option<String>,
    pub contaminant__created_at: Option<String>,
    pub contaminant__updated_at: Option<String>,
    pub contaminant__analysis_uid: Option<String>,
    pub contaminant__bunker_uid: Option<String>,
    pub facility__uid: Option<String>,
    pub facility__name: Option<String>,
    pub facility__sort_code: Option<String>,
    pub facility__contaminant_history_detail_report: Option<bool>,
    pub shipment__uid: Option<String>,
    pub contract__uid: Option<String>,
    pub waste_generator__uid: Option<String>,
    pub waste_generator__name: Option<String>,
    pub exporter__name: Option<String>,
    pub exporter__address: Option<String>,
    pub contract__external_reference_id: Option<String>,
    pub detection__gcp_highlight_image_path: Option<String>,
    pub detection__gcp_image_path: Option<String>,
    pub client__uid: Option<String>,
    pub contaminant_user_favorite__uid: Option<String>,
    pub contaminant_user_favorite__is_favorite: Option<bool>,
}

impl Contaminant {
    /// Converts a MongoDB BSON document into a [`Contaminant`] instance.
    ///
    /// # Arguments
    ///
    /// * `doc` - A reference to a BSON document from MongoDB.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Contaminant)` on success, or an error if deserialization fails.
    ///
    /// # Errors
    ///
    /// Returns an error if the document structure does not match the `Contaminant` schema.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mongodb::bson::doc;
    /// use mcp_contaminants::Contaminant;
    ///
    /// # fn example() -> Result<(), mongodb::bson::de::Error> {
    /// let doc = doc! {
    ///     "contaminant__uid": "cont-001",
    ///     "facility__uid": "fac-001"
    /// };
    /// let contaminant = Contaminant::from_document(&doc)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_document(doc: &mongodb::bson::Document) -> Result<Self, mongodb::bson::de::Error> {
        mongodb::bson::from_document(doc.clone())
    }

    /// Converts this contaminant into a MongoDB BSON document.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Document)` on success, or an error if serialization fails.
    ///
    /// # Errors
    ///
    /// Returns an error if any field cannot be serialized to BSON.
    pub fn to_document(&self) -> Result<mongodb::bson::Document, mongodb::bson::ser::Error> {
        mongodb::bson::to_document(self)
    }
}

impl Default for Contaminant {
    fn default() -> Self {
        Self {
            contaminant__uid: None,
            contaminant__is_verified: None,
            contaminant__is_correct: None,
            contaminant__is_gpt_verified: None,
            contaminant__is_hidden: None,
            contaminant__reason: None,
            contaminant__notes: None,
            analysis__local_notes: None,
            analysis__notes: None,
            mask__gcp_image_path: None,
            mask__gcp_highlight_image_path: None,
            contaminant__waste_item_uid: None,
            wasteitem__friendly_name: None,
            wasteitem__local_friendly_name: None,
            analysis__estimated_size: None,
            analysis__material: None,
            analysis__local_material: None,
            bunker__gate_number: None,
            shipment__entry_timestamp: None,
            shipment__license_plate: None,
            photo__captured_datetime: None,
            contaminant__created_at: None,
            contaminant__updated_at: None,
            contaminant__analysis_uid: None,
            contaminant__bunker_uid: None,
            facility__uid: None,
            facility__name: None,
            facility__sort_code: None,
            facility__contaminant_history_detail_report: None,
            shipment__uid: None,
            contract__uid: None,
            waste_generator__uid: None,
            waste_generator__name: None,
            exporter__name: None,
            exporter__address: None,
            contract__external_reference_id: None,
            detection__gcp_highlight_image_path: None,
            detection__gcp_image_path: None,
            client__uid: None,
            contaminant_user_favorite__uid: None,
            contaminant_user_favorite__is_favorite: None,
        }
    }
}
