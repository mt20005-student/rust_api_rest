use serde::{Deserialize, Serialize};


#[derive(Deserialize)]
pub struct SumaRequest {
    pub a: f64,
    pub b: f64,
}

#[derive(Serialize)]
pub struct SumaResponse {
    pub resultado: f64,    
}