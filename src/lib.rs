// use rand::{self, random};
use std::collections::HashMap;
use std::hash::Hash;

// #[derive(Default)]
pub struct StoryBuilder<L> {
    name: String,
    sections: HashMap<L, Box<dyn StorySection<L>>>,
}

impl<L> StoryBuilder<L>
where
    L: Eq + Hash,
{
    fn builder(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            sections: HashMap::new(),
        }
    }
    fn add_section<S: StorySection<L> + 'static>(&mut self, label: L, section: S) {
        self.sections.insert(label, Box::new(section));
    }
}

pub trait StorySection<L: Eq + Hash> {
    fn next_section(&self) -> Option<L>;
}

// maybe i could just use a hashmap for this
// the option and the corresponding next label in the main hashmap?
pub struct OptionSelectSection<L> {
     initial_text: &'static str,    // The initial question of the option eg: x happened, how do you respond?
     options: Vec<&'static str>,    // The text options available to the player 
     next_sections: Vec<Option<L>>, // The list of next story sections depending on answers
}

impl<L> OptionSelectSection<L> {
     pub fn new(initial_text: &'static str, label: Vec<L>) -> Self {    // why is the label a vec of L
          OptionSelectSection { 
               initial_text, 
               options: Vec::new(), 
               next_sections: Vec::new(),    // dont think this is gonna work or it might idk
          }
     }
}

impl<L: Clone + Eq + Hash> StorySection<L> for OptionSelectSection<L> {
     fn next_section(&self) -> Option<L> {
          todo!()  
          // Ideas
          // - Check that options and next_sections are the same length
          // - 
     }
}

pub struct TextSection<L> {
    next: Option<L>,
    text: &'static str,
}

impl<L> TextSection<L> {
    pub fn new(text: &'static str, label: L) -> Self {
        TextSection {
            text,
            next: Some(label),
        }
    }

    pub fn new_end(text: &'static str) -> Self {
        TextSection { text, next: None }
    }
}

impl<L: Clone + Eq + Hash> StorySection<L> for TextSection<L> {
    fn next_section(&self) -> Option<L> {
        self.next.clone()
    }
}

// pub struct RandomSection<L: 'static> {
//     nexts: &'static [L],
// }

// impl<L> RandomSection<L> {
//     pub fn new(nexts: &'static [L]) -> Self {
//         RandomSection { nexts }
//     }
// }

// impl<L> StorySection<L> for RandomSection<L> {
//     fn next_section() -> Option<L> {
//         random(self.next)
//     }
// }
