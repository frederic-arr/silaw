mod materialized {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Provision<T> {
        pub id: String,
        pub number: String,

        #[serde(flatten)]
        pub data: ProvisionData<T>,

        pub enactmend_date: u64,
        pub enactment_source: String,
        pub effective_from: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(tag = "status", rename_all = "snake_case")]
    pub enum ProvisionData<T> {
        Repealed {
            effective_until: u64,
            repeal_date: u64,
            repeal_source: String,
            content: T,
        },

        #[serde(untagged)]
        Enacted(T),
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
        pub content: ActContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Book {
        pub heading: String,

        #[serde(flatten)]
        pub content: BookContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Part {
        pub heading: String,

        #[serde(flatten)]
        pub content: PartContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Title {
        pub heading: String,

        #[serde(flatten)]
        pub content: TitleContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Chapter {
        pub heading: String,

        #[serde(flatten)]
        pub content: ChapterContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Section {
        pub heading: String,

        #[serde(flatten)]
        pub articles: SectionContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Article {
        pub heading: String,

        #[serde(flatten)]
        pub content: ArticleContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Paragraph {
        #[serde(flatten)]
        pub content: ParagraphContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Letter {
        #[serde(flatten)]
        pub content: LetterContent,
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ActContent {
        Books(Vec<Provision<Book>>),
        Parts(Vec<Provision<Part>>),
        Title(Vec<Provision<Title>>),
        Chapters(Vec<Provision<Chapter>>),
        Sections(Vec<Provision<Section>>),
        Articles(Vec<Provision<Article>>),
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum BookContent {
        Parts(Vec<Provision<Part>>),
        Title(Vec<Provision<Title>>),
        Chapters(Vec<Provision<Chapter>>),
        Sections(Vec<Provision<Section>>),
        Articles(Vec<Provision<Article>>),
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum PartContent {
        Title(Vec<Provision<Title>>),
        Chapters(Vec<Provision<Chapter>>),
        Sections(Vec<Provision<Section>>),
        Articles(Vec<Provision<Article>>),
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum TitleContent {
        Chapters(Vec<Provision<Chapter>>),
        Sections(Vec<Provision<Section>>),
        Articles(Vec<Provision<Article>>),
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ChapterContent {
        Sections(Vec<Provision<Section>>),
        Articles(Vec<Provision<Article>>),
    }

    type SectionContent = Vec<Provision<Article>>;

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ArticleContent {
        Sentences(Vec<String>),
        Paragraphs(Vec<Provision<Paragraph>>),

        #[serde(untagged)]
        Enumeration(Enumeration<Provision<Letter>>),
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ParagraphContent {
        Sentences(Vec<String>),

        #[serde(untagged)]
        Enumeration(Enumeration<Provision<Letter>>),
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum LetterContent {
        Text(String),
    }
}

use materialized::*;

fn main() {
    let act = Act {
        title: "My act with a very long title".to_string(),
        short_title: "The Act".to_string(),
        content: ActContent::Books(vec![Provision {
            id: "shrt/bk_1".to_string(),
            number: "1".to_string(),
            effective_from: 0,
            enactmend_date: 0,
            enactment_source: "".to_string(),
            data: ProvisionData::Enacted(Book {
                heading: "".to_string(),
                content: BookContent::Articles(vec![
                    Provision {
                        id: "shrt/bk_1/art_1".to_string(),
                        number: "1".to_string(),
                        effective_from: 0,
                        enactmend_date: 0,
                        enactment_source: "".to_string(),
                        data: ProvisionData::Enacted(Article {
                            heading: "Scope".to_string(),
                            content: ArticleContent::Sentences(vec![
                                "This is the content".to_string(),
                            ]),
                        }),
                    },
                    Provision {
                        id: "shrt/bk_1/art_2".to_string(),
                        number: "2".to_string(),
                        effective_from: 0,
                        enactmend_date: 0,
                        enactment_source: "".to_string(),
                        data: ProvisionData::Enacted(Article {
                            heading: "Scope".to_string(),
                            content: ArticleContent::Enumeration(Enumeration {
                                introduction: "Introduction to my list:".to_string(),
                                items: vec![Provision {
                                    id: "shrt/bk_1/art_2/let_a".to_string(),
                                    number: "a".to_string(),
                                    effective_from: 0,
                                    enactmend_date: 0,
                                    enactment_source: "".to_string(),
                                    data: ProvisionData::Enacted(Letter {
                                        content: LetterContent::Text("my text".to_string()),
                                    }),
                                }],
                            }),
                        }),
                    },
                    Provision {
                        id: "shrt/bk_1/art_3".to_string(),
                        number: "3".to_string(),
                        effective_from: 0,
                        enactmend_date: 0,
                        enactment_source: "".to_string(),
                        data: ProvisionData::Enacted(Article {
                            heading: "Scope".to_string(),
                            content: ArticleContent::Paragraphs(vec![Provision {
                                id: "shrt/bk_1/art_3/par_1".to_string(),
                                number: "1".to_string(),
                                effective_from: 0,
                                enactmend_date: 0,
                                enactment_source: "".to_string(),
                                data: ProvisionData::Enacted(Paragraph {
                                    content: ParagraphContent::Sentences(vec![
                                        "My sentence".to_string(),
                                    ]),
                                }),
                            }]),
                        }),
                    },
                    Provision {
                        id: "shrt/bk_1/art_4".to_string(),
                        number: "1".to_string(),
                        effective_from: 0,
                        enactmend_date: 0,
                        enactment_source: "".to_string(),
                        data: ProvisionData::Repealed {
                            effective_until: 0,
                            repeal_date: 0,
                            repeal_source: "".to_string(),
                            content: Article {
                                heading: "Scope".to_string(),
                                content: ArticleContent::Sentences(vec![
                                    "This is the content".to_string(),
                                ]),
                            },
                        },
                    },
                    Provision {
                        id: "shrt/bk_1/art_5".to_string(),
                        number: "4".to_string(),
                        effective_from: 0,
                        enactmend_date: 0,
                        enactment_source: "".to_string(),
                        data: ProvisionData::Enacted(Article {
                            heading: "Scope".to_string(),
                            content: ArticleContent::Paragraphs(vec![Provision {
                                id: "shrt/bk_1/art_5/par_1".to_string(),
                                number: "1".to_string(),
                                effective_from: 0,
                                enactmend_date: 0,
                                enactment_source: "".to_string(),
                                data: ProvisionData::Enacted(Paragraph {
                                    content: ParagraphContent::Enumeration(Enumeration {
                                        introduction: "Introduction to my list:".to_string(),
                                        items: vec![Provision {
                                            id: "shrt/bk_1/art_5/par_1/let_a".to_string(),
                                            number: "a".to_string(),
                                            effective_from: 0,
                                            enactmend_date: 0,
                                            enactment_source: "".to_string(),
                                            data: ProvisionData::Enacted(Letter {
                                                content: LetterContent::Text("my text".to_string()),
                                            }),
                                        }],
                                    }),
                                }),
                            }]),
                        }),
                    },
                ]),
            }),
        }]),
    };

    let ser = serde_yaml::to_string(&act).unwrap();
    println!("{ser}");

    // let de: Act = serde_yaml::from_str(&ser).unwrap();
    // dbg!(&de);

    // assert_eq!(act, de);
}
