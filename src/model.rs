use gltf::import_slice;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

#[wasm_bindgen]
#[derive(Default, Clone)]
pub(crate) struct Model {
    // Fields must be private for wasm_bindgen compatibility
    vertices: Vec<f32>,
    indices: Vec<u32>,
}

#[wasm_bindgen]
impl Model {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn fetch(url: &str) -> Result<Vec<u8>, JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let resp_value = JsFuture::from(window.fetch_with_str(url)).await?;
        let resp: web_sys::Response = resp_value.dyn_into()?;

        if !resp.ok() {
            return Err(JsValue::from_str("Failed to fetch model"));
        }

        let array_buffer = JsFuture::from(resp.array_buffer()?).await?;

        // --- THE FIX ---
        // Convert the JsValue (ArrayBuffer) into a Rust Vec<u8>
        let uint8_array = js_sys::Uint8Array::new(&array_buffer);
        let mut bytes = vec![0; uint8_array.length() as usize];
        uint8_array.copy_to(&mut bytes);

        Ok(bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Model {
        let (document, buffers, _) = gltf::import_slice(bytes).expect("Failed to parse GLB");
        // ... rest of your parsing logic as before ...
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for mesh in document.meshes() {
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
                if let Some(iter) = reader.read_positions() {
                    for pos in iter {
                        vertices.push(pos[0]);
                        vertices.push(pos[1]);
                        vertices.push(pos[2]);
                    }
                }
                if let Some(iter) = reader.read_indices() {
                    indices.extend(iter.into_u32());
                }
            }
        }
        Model { vertices, indices }
    }

    // Getters for JavaScript to access the data
    #[wasm_bindgen(getter)]
    pub fn vertices(&self) -> Vec<f32> {
        self.vertices.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn indices(&self) -> Vec<u32> {
        self.indices.clone()
    }
}
