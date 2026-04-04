mod materialized {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Provision<T> {
        pub id: String,
        pub number: String,

        #[serde(flatten)]
        pub body: T,
        // TODO: Each provision has a source and a date where it is in force
    }

    /// The introductory sentence and the items in the list form a coherent sentence
    /// that can be read in one go. As such, each individual item should not be a
    /// complete sentence
    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Enumeration<T> {
        pub introduction: String,
        pub items: Vec<T>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Act {
        pub title: String,
        pub short_title: String,

        #[serde(flatten)]
        pub content: Vec<Provision<Article>>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Article {
        pub heading: String,

        #[serde(flatten)]
        pub content: String,
    }
}

use materialized::*;

fn main() {
    let act = Act {
        title: "My act with a very long title".to_string(),
        short_title: "The Act".to_string(),
        content: vec![
            Provision {
                id: "shrt/art_1".to_string(),
                number: "1".to_string(),
                body: Article {
                    heading: "Scope".to_string(),
                    content: "This is the content".to_string(),
                },
            },
            Provision {
                id: "shrt/art_2".to_string(),
                number: "2".to_string(),
                body: Article {
                    heading: "Scope".to_string(),
                    content: "This is the content".to_string(),
                },
            },
        ],
    };

    let ser = serde_yaml::to_string(&act).unwrap();
    println!("{ser}");

    // let de: Act = serde_yaml::from_str(&ser).unwrap();
    // dbg!(&de);

    // assert_eq!(act, de);
}
