use std::collections::HashMap;
use std::hash::Hash;

struct StoryBuilder<'a, L> {
    name: String,
    sections: HashMap<L, &'a str>,  
}

impl<'a, L> StoryBuilder<'a, L> where L: Eq + Hash, { 
   fn builder(name: String, sections: HashMap<L, &'a str>) -> Self {
        Self { name, sections }
   }
   fn add_section(&mut self, label: L, text: &'a str) {
        self.sections.insert(label, text);
   }
}