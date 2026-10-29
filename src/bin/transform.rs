use std::{ io::BufWriter, fs::File, error::Error, collections::HashMap };

use serde::{ Deserialize, Serialize };

#[derive(Debug, Deserialize, Serialize)]
struct Recipes {
    num_breakfast: i8,
    num_lunch: i8,
    num_dinner: i8,
    breakfast: Vec<Meal>,
    lunch: Vec<Meal>,
    dinner: Vec<Meal>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Meal {
    name: String,
    ingredients: HashMap<String, i32>,
    instructions: Option<String>,
    #[serde(default)]
    seasonings: HashMap<String,i32>,
}

fn fetch_yaml(file_path: &str) -> Result<Recipes, Box<dyn Error>> {
    let yaml_file = File::open(file_path)?;
    let recipes: Recipes = serde_saphyr::from_reader(yaml_file)?;

    Ok(recipes)
}

fn write_json(recipes: Recipes) -> Result<(), Box<dyn Error>> {
    let json_file = File::create("../../recipes.json")?;
    let writer = BufWriter::new(json_file);
    
    serde_json::to_writer_pretty(writer, &recipes)?;
    println!("Succesful write!");
    
    Ok(())
}

fn main() {
    let recipes_file = "../../recipes.yaml";
    let my_recipies = fetch_yaml(recipes_file);

    // using unwrap to panic on any error in yaml deserialization
    let _ = write_json(my_recipies.unwrap());
}
