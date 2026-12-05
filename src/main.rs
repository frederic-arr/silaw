use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Article {
    pub heading: String,
    pub content: String,
}

fn main() {
    // let act = Act {
    //     title: "My act with a very long title".to_string(),
    //     short_title: "The Act".to_string(),
    //     content: vec![
    //         Provision {
    //             id: "shrt/art_1".to_string(),
    //             number: "1".to_string(),
    //             body: Article {
    //                 heading: "Scope".to_string(),
    //                 content: "This is the content".to_string(),
    //             },
    //         },
    //         Provision {
    //             id: "shrt/art_2".to_string(),
    //             number: "2".to_string(),
    //             body: Article {
    //                 heading: "Scope".to_string(),
    //                 content: "This is the content".to_string(),
    //             },
    //         },
    //     ],
    // };

    // let act = Act {
    //     id: "shrt".to_string(),
    //     title: "My act with a very long title".to_string(),
    //     short_title: Some("The Act".to_string()),
    //     as_enacted_source: todo!(),
    //     articles: todo!(),
    //     effects: todo!(),
    // };

    // let ser = serde_yaml::to_string(&act).unwrap();
    // println!("{ser}");

    // let de: Act = serde_yaml::from_str(&ser).unwrap();
    // dbg!(&de);

    // assert_eq!(act, de);
}
