use std::{ io::BufWriter, fs::File, error::Error };
use crate::Recipes;

pub fn fetch_yaml(file_path: &str) -> Result<Recipes, Box<dyn Error>> {
    let yaml_file = File::open(file_path)?;
    let recipes: Recipes = serde_saphyr::from_reader(yaml_file)?;

    Ok(recipes)
}

pub fn write_json(recipes: Recipes) -> Result<(), Box<dyn Error>> {
    let json_file = File::create("rust_recipes.json")?;
    let writer = BufWriter::new(json_file);
    
    serde_json::to_writer_pretty(writer, &recipes)?;
    println!("Succesful write!");
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use serde_json::Value;

    #[test]
    fn test_transform() -> Result<(),Box<dyn Error>> {
        let yams = "rust_recipes_test.yaml";
        let strings = fs::read_to_string("rust_recipes_test.json")?;

        let recipies = fetch_yaml(yams)?;
        let _ = write_json(recipies)?;
        
        let transformed_s = fs::read_to_string("rust_recipes.json")?;

        let jason: Value = serde_json::from_str(&strings)?;
        let transformed: Value = serde_json::from_str(&transformed_s)?;

        assert_eq!(jason, transformed);
        Ok(())    
    }
}

