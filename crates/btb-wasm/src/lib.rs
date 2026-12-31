//! Browser boundary: JSON commands in, JSON view out.

use btb_workspace::Workspace;
use wasm_bindgen::prelude::*;

/// The Rust-owned application state.
#[wasm_bindgen]
#[derive(Default)]
pub struct App(Workspace);

#[wasm_bindgen]
impl App {
    /// Create an empty workspace.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Current view as JSON.
    pub fn view(&self) -> String {
        self.0.view_json()
    }

    /// Apply a command and return the new view.
    ///
    /// # Errors
    /// Returns the rejection reason; state is unchanged.
    pub fn dispatch(&mut self, command: &str) -> Result<String, JsError> {
        self.0.dispatch(command).map_err(|e| JsError::new(&e))?;
        Ok(self.0.view_json())
    }

    /// Serialised plan for persistence or download.
    ///
    /// # Errors
    /// Fails when there is no plan.
    pub fn save(&self) -> Result<String, JsError> {
        self.0.save().map_err(|e| JsError::new(&e))
    }

    /// Restore a persisted plan without adding an undo step.
    ///
    /// # Errors
    /// Rejects malformed or foreign documents.
    pub fn restore(&mut self, json: &str) -> Result<String, JsError> {
        self.0.restore(json).map_err(|e| JsError::new(&e))?;
        Ok(self.0.view_json())
    }

    /// Markdown handoff packet.
    ///
    /// # Errors
    /// Refused while blocking issues remain.
    pub fn markdown(&self) -> Result<String, JsError> {
        self.0.markdown().map_err(|e| JsError::new(&e))
    }
}
