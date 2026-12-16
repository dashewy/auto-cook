pub mod transform;

use std::collections::HashMap;
use serde::{ Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Recipes {
    pub num_breakfast: i8,
    pub num_lunch: i8,
    pub num_dinner: i8,
    pub breakfast: Vec<Meal>,
    pub lunch: Vec<Meal>,
    pub dinner: Vec<Meal>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Meal {
    pub name: String,
    pub ingredients: HashMap<String, i32>,
    pub instructions: Option<String>,
    #[serde(default)]
    pub seasonings: HashMap<String,i32>,
}

