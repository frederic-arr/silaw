mod model;
use model::*;

fn main() {
    let act = Act {
        full_name: "Loi sur l'unification du droit de la procédure pénale".to_string(),
        short_name: "LUdpp".to_string(),
        authority: "Gouverneur".to_string(),
        content: ActContent::Articles(vec![Article {
            name: "Champ d'application".to_string(),
            content: ArticleContent::Text {
                description: "Test".to_string(),
            },
        }]),
    };

    let yaml = serde_yaml::to_string(&act).unwrap();
    println!("{yaml}");
}
