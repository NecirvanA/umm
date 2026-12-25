use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuleCard {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
}

pub const ADJECTIVES: &[&str] = &[
    "Sweaty", "Haunted", "Spicy", "Invisible", "Grumpy", "Sparkly", "Suspicious", "Tiny",
    "Giant", "Forbidden", "Sticky", "Soggy", "Fancy", "Clumsy", "Dramatic", "Sleepy",
    "Nuclear", "Fluffy", "Salty", "Turbo", "Cursed", "Melting", "Polite", "Feral",
    "Gassy", "Glittery", "Rusty", "Squeaky", "Chaotic", "Boiled", "Magnetic", "Paranoid",
    "Vintage", "Crunchy", "Confused", "VIP", "Shy", "Bouncy", "Toxic", "Musical",
    "Frozen", "Sassy", "Fuzzy", "Slippery", "Ancient", "Cheap", "Stinky", "Electric",
    "Chubby", "Slick", "Angry", "Jealous", "Loud", "Secret", "Crispy", "Dizzy",
    "Lonely", "Nervous", "Proud", "Royal", "Spooky", "Wild", "Wobbly", "Zero-G",
    "Bitter", "Cosmic", "Damp", "Edible", "Flying", "Greasy", "Hairy", "Itchy",
    "Jiggly", "Lazy", "Muddy", "Noisy", "Oily", "Plastic", "Radioactive", "Sarcastic",
    "Toasty", "Unlucky", "Velvet", "Wicked", "Zesty", "Allergic", "Bald", "Caffeinated",
    "Deflated", "Enchanted", "Flaming", "Gigantic", "Humble", "Imported", "Jolly", "Karate",
    "Leaky", "Micro", "Naughty", "Overpriced", "Pirate", "Quirky", "Robotic", "Shady",
    "Tangled", "Unemployed", "Victorian", "Whispering", "Yawning", "Zombie", "Awkward", "Bubbly",
    "Checkered", "Desperate", "Emotional", "Fabulous", "Grinning", "Hyper", "Inflatable", "Jumbo",
    "Ketchup-Covered", "Lopsided", "Majestic", "Naked", "Optimistic", "Puffy", "Runaway", "Scared",
    "Thirsty", "Upside-Down", "Volcanic", "Waterproof",
];

pub const NOUNS: &[&str] = &[
    "Badger", "Toast", "Grandma", "Vacuum", "Pickle", "Dentist", "Flamingo", "Pancake",
    "Hamster", "Tractor", "Waffle", "Wizard", "Cactus", "Pigeon", "Submarine", "Noodle",
    "Kangaroo", "Spaghetti", "Trombone", "Goblin", "Toaster", "Walrus", "Avocado", "Ninja",
    "Cheese", "Penguin", "Lawnmower", "Sausage", "Tornado", "Poodle", "Volcano", "Plumber",
    "Burrito", "Octopus", "Skateboard", "Raccoon", "Banjo", "Muffin", "Sloth", "Kazoo",
    "Donut", "Llama", "Hammock", "Squirrel", "Astronaut", "Banana", "Cupcake", "Tuba",
    "Wombat", "Pretzel", "Yeti", "Unicorn", "Broccoli", "Seagull", "Trampoline", "Clown",
    "Meatball", "Hedgehog", "Scooter", "Bubblegum", "Pirate", "Blender", "Duck", "Churro",
    "Moose", "Pineapple", "Spoon", "Cowboy", "Sushi", "Narwhal", "Mattress", "Goose",
    "Bagel", "Broom", "Camel", "Dinosaur", "Elevator", "Ferret", "Garlic", "Hippo",
    "Igloo", "Jellyfish", "Kettle", "Lobster", "Marshmallow", "Nacho", "Ostrich", "Pillow",
    "Quokka", "Robot", "Sandwich", "Turtle", "Umbrella", "Vampire", "Whale", "Xylophone",
    "Yogurt", "Zebra", "Accordion", "Backpack", "Catapult", "Dolphin", "Eyebrow", "Forklift",
    "Giraffe", "Helmet", "Iceberg", "Jackhammer", "Kayak", "Lemonade", "Microwave", "Nugget",
    "Onion", "Parachute", "Quicksand", "Rollercoaster", "Snowman", "Teapot", "Unicycle", "Vending Machine",
    "Wheelbarrow", "Yo-Yo", "Zucchini", "Bathtub", "Casserole", "Doorknob", "Espresso", "Fountain",
    "Gargoyle", "Hotdog", "Juggler", "Kilt", "Leprechaun", "Mitten", "Napkin", "Omelette",
    "Pinata", "Sock", "Thermos", "Typewriter", "Wig", "Zipper",
];

pub fn all_rule_cards() -> Vec<RuleCard> {
    vec![
        rule("whisper", "Library Mode", "You must whisper every single clue.", "Voice"),
        rule("robot", "Beep Boop", "Speak like a monotone robot with zero emotion.", "Voice"),
        rule("pirate", "Ahoy!", "Talk like a pirate for your entire turn.", "Voice"),
        rule("commentator", "Play-by-Play", "Describe everything like a hyped sports commentator.", "Voice"),
        rule("operatic", "Grand Opera", "Sing your clues dramatically like an opera singer.", "Voice"),
        rule("slowmo", "Slow Motion", "Talk in exaggerated slow motion.", "Voice"),
        rule("chipmunk", "Squeaky Pitch", "Speak in the highest pitch voice you can manage.", "Voice"),
        rule("villain", "Evil Mastermind", "Sound like a dramatic movie villain hatching a plot.", "Voice"),
        rule("no-it", "Ban 'IT'", "You cannot say the word 'IT'.", "Forbidden"),
        rule("no-the", "Ban 'THE'", "You cannot say the word 'THE'.", "Forbidden"),
        rule("no-a", "Ban 'A' & 'AN'", "You cannot say 'A' or 'AN'.", "Forbidden"),
        rule("no-is", "Ban 'IS' & 'ARE'", "You cannot say 'IS' or 'ARE'.", "Forbidden"),
        rule("no-like", "Ban 'LIKE'", "You cannot say the word 'LIKE'.", "Forbidden"),
        rule("no-you", "Ban 'YOU'", "You cannot say 'YOU' or 'YOUR'.", "Forbidden"),
        rule("no-s", "No S Words", "Avoid words starting with the letter S.", "Challenge"),
        rule("no-yes-no", "Mute Nodding", "You cannot say 'YES', 'NO', or 'YEAH'.", "Forbidden"),
        rule("question-only", "Only Questions", "Every sentence you say must sound like a question?", "Style"),
        rule("three-words", "Caveman Talk", "Use at most 3 words per sentence.", "Style"),
        rule("one-breath", "Deep Breath", "Clue quickly — start every new card with a giant gasp.", "Style"),
        rule("exploded", "Michael Bay", "End every description with '...and then it exploded!'", "Style"),
        rule("in-bed", "Fortune Cookie", "End every sentence with '...in my kitchen.'", "Style"),
        rule("rhymes", "Poet Mode", "Slip at least one rhyme into every card you describe.", "Challenge"),
        rule("clap-word", "Clap Trap", "Clap once before every word of the phrase you start describing.", "Action"),
        rule("hold-nose", "Stuffy Nose", "Pinch your nose shut while describing (if on cam/voice!).", "Action"),
        rule("no-hands", "T-Rex Arms", "No hand gestures — keep your arms tucked in tight.", "Action"),
        rule("stand-up", "Stand & Deliver", "Stand up while giving clues this turn.", "Action"),
        rule("eyes-closed", "Blindfolded", "Keep your eyes squeezed shut while describing.", "Action"),
        rule("movie-trailer", "Trailer Voice", "Start every card with 'In a world where...'", "Voice"),
        rule("apologize", "Super Polite", "Say 'Sorry' every time you switch to a new card.", "Style"),
        rule("news-anchor", "Breaking News", "Deliver every clue like a serious TV news anchor.", "Voice"),
        rule("royal", "Your Majesty", "Refer to yourself as 'WE' instead of 'I' or 'ME'.", "Style"),
        rule("backwards-order", "Noun First!", "You MUST describe Card B (the noun) before Card A!", "Challenge"),
    ]
}

fn rule(id: &str, title: &str, description: &str, category: &str) -> RuleCard {
    RuleCard {
        id: id.to_string(),
        title: title.to_string(),
        description: description.to_string(),
        category: category.to_string(),
    }
}
