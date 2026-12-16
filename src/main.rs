use rust_cook::transform::fetch_yaml;

fn main() {
    let recipes_file = "rust_recipes.yaml";
    let my_recipies = fetch_yaml(recipes_file);

    println!("{:?}", my_recipies)
}
