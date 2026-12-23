//! A paste payload crossing from components to JavaScript.

use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::{ImageData, PasteEvent as NativePasteEvent, PastedFile};

/// What the user pasted into a field.
///
/// Rust components pass this to JavaScript as the native `PasteEvent`: files
/// are real `File` objects, `too_large` entries carry only name, type and
/// size, and `uris` are the local `file:` URLs copied in a file manager.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PasteEventPayload {
    /// The plain text, empty when the clipboard held none.
    pub text: String,
    /// The same content as HTML (`text/html`), empty when none.
    pub html: String,
    /// Files with their bytes, in the platform's order.
    pub files: Vec<PastedFile>,
    /// Files larger than the field's `pasteMaxSize`, without their bytes.
    pub too_large: Vec<PastedFile>,
    /// Absolute `file:` URLs of local files copied in a file manager.
    pub uris: Vec<String>,
}

impl PasteEventPayload {
    /// Copies the native event for a component event payload.
    pub fn from_native(event: &NativePasteEvent) -> Self {
        Self {
            text: event.text.clone(),
            html: event.html.clone(),
            files: event.files.clone(),
            too_large: event.too_large.clone(),
            uris: event.uris.clone(),
        }
    }
}

impl JsValue for PasteEventPayload {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("PasteEvent", |_| {
            "/** What the user pasted into a field: text, files as `File`s, unread files and local `file:` URLs. */\n\
             export type PasteEvent = import(\"./nsh/types\").PasteEvent;"
                .to_owned()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        // Components report pastes to JS; Rust components use `nsh_core::PasteEvent`.
        Err(value.expected("a paste event"))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let object = owned.get().raw();
        host.set_field(object, "text", host.new_string(&self.text)?)?;
        host.set_field(object, "html", host.new_string(&self.html)?)?;

        let mut file_values = Vec::with_capacity(self.files.len());
        for file in &self.files {
            let data = ImageData::new(file.data.clone());
            file_values.push(host.new_file(&data, &file.mime, &file.name, None)?);
        }
        host.set_field(object, "files", host.new_array(file_values)?)?;

        let mut unread_values = Vec::with_capacity(self.too_large.len());
        for file in &self.too_large {
            let item = JsOwned::new(host, host.new_object()?);
            let item_object = item.get().raw();
            host.set_field(item_object, "name", host.new_string(&file.name)?)?;
            host.set_field(item_object, "type", host.new_string(&file.mime)?)?;
            host.set_field(item_object, "size", host.new_number(file.len as f64))?;
            unread_values.push(item.into_raw());
        }
        host.set_field(object, "tooLarge", host.new_array(unread_values)?)?;

        let mut uri_values = Vec::with_capacity(self.uris.len());
        for uri in &self.uris {
            uri_values.push(host.new_string(uri)?);
        }
        host.set_field(object, "uris", host.new_array(uri_values)?)?;
        Ok(owned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_paste_is_copied_field_for_field() {
        let mut native = NativePasteEvent::new("hello");
        native.html = "<b>hello</b>".into();
        native
            .files
            .push(PastedFile::new("shot.png", "image/png", vec![1, 2]));
        native
            .too_large
            .push(PastedFile::too_large("huge.png", "image/png", 99));
        native.uris.push("file:///tmp/shot.png".into());
        let payload = PasteEventPayload::from_native(&native);
        assert_eq!(payload.text, "hello");
        assert_eq!(payload.html, "<b>hello</b>");
        assert_eq!(payload.files[0].name, "shot.png");
        assert_eq!(payload.too_large[0].len, 99);
        assert_eq!(payload.uris, ["file:///tmp/shot.png"]);
    }
}
