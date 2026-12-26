pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateUploadLinkRequestIn {
    /// An id you generated (asset_ and a lowercase UUID v4) for the presentation a PowerPoint file over 100 MiB makes: it is created under that id, so if the upload's answer is lost you find it with GET /api/v0/assets/{asset_id}, and an upload naming an id you already created answers that presentation. Ignored for other files
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_asset_id: Option<String>,
    /// The name of the file you will send, which decides what it becomes, as in POST /api/v0/assets/create-from-file: a .md, .markdown, .txt or .text file an Athena document, a .html or .htm file a user interface, a .docx file a Word document and a .pptx, .pptm, .ppsx, .ppsm, .potx, .potm, .ppt or .pps file a presentation
    #[serde(default)]
    pub file_name: String,
    /// Fire the workspace's "When a file is uploaded" triggers for the asset the file makes, as a person's upload in Athena's apps does. Ignored for a link an agent run asks for (an agent's creates fire none)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fires_upload_triggers: Option<bool>,
    /// Save the presentation the file makes as a template, which New Presentation's template picker lists, as POST /api/asset/pptx-studio/create-from-upload's is_template does. Only for a PowerPoint file; any other file is refused with 422
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_template: Option<bool>,
    /// Folder to put the new asset in; you need EDIT on it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_folder_id: Option<String>,
    /// Title for the new asset; defaults to the file's name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Workspace to create the asset in; defaults to parent_folder_id's, else your current one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
}

impl CreateUploadLinkRequestIn {
    pub fn builder() -> CreateUploadLinkRequestInBuilder {
        <CreateUploadLinkRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateUploadLinkRequestInBuilder {
    client_asset_id: Option<String>,
    file_name: Option<String>,
    fires_upload_triggers: Option<bool>,
    is_template: Option<bool>,
    parent_folder_id: Option<String>,
    title: Option<String>,
    workspace_id: Option<String>,
}

impl CreateUploadLinkRequestInBuilder {
    pub fn client_asset_id(mut self, value: impl Into<String>) -> Self {
        self.client_asset_id = Some(value.into());
        self
    }

    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn fires_upload_triggers(mut self, value: bool) -> Self {
        self.fires_upload_triggers = Some(value);
        self
    }

    pub fn is_template(mut self, value: bool) -> Self {
        self.is_template = Some(value);
        self
    }

    pub fn parent_folder_id(mut self, value: impl Into<String>) -> Self {
        self.parent_folder_id = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateUploadLinkRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file_name`](CreateUploadLinkRequestInBuilder::file_name)
    pub fn build(self) -> Result<CreateUploadLinkRequestIn, BuildError> {
        Ok(CreateUploadLinkRequestIn {
            client_asset_id: self.client_asset_id,
            file_name: self.file_name.ok_or_else(|| BuildError::missing_field("file_name"))?,
            fires_upload_triggers: self.fires_upload_triggers,
            is_template: self.is_template,
            parent_folder_id: self.parent_folder_id,
            title: self.title,
            workspace_id: self.workspace_id,
        })
    }
}

