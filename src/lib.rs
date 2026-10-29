use std::{fs::File, error::Error, collections::HashMap};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Recipes {
    pub num_breakfast: i8,
    pub num_lunch: i8,
    pub num_dinner: i8,
    pub breakfast: Vec<Meal>,
    pub lunch: Vec<Meal>,
    pub dinner: Vec<Meal>,
}

#[derive(Debug, Deserialize)]
pub struct Meal {
    pub name: String,
    pub ingredients: HashMap<String, i32>,
    pub instructions: Option<String>,
    #[serde(default)]
    pub seasonings: HashMap<String,i32>,
}

pub fn fetch_yaml(file_path: &str) -> Result<Recipes, Box<dyn Error>> {
    let yaml_file = File::open(file_path)?;
    let recipes: Recipes = serde_saphyr::from_reader(yaml_file)?;

    Ok(recipes)
}
