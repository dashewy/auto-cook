use rust_cook::fetch_yaml;

fn main() {
    let recipes_file = "recipes.yaml";
    let my_recipies = fetch_yaml(recipes_file);

    println!("{:?}", my_recipies)
}
