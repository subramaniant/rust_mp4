pub struct ExpressionAudioStyle {
    pub rate_offset: i32,
    pub tts_volume: i32,
    pub pitch_factor: f32,
    pub gain_db: f32,
    pub pause_after: f32,
}

pub fn expression_audio_style(expression: Option<&str>) -> ExpressionAudioStyle {
    match expression
        .unwrap_or("neutral")
        .to_ascii_lowercase()
        .as_str()
    {
        "angry" => ExpressionAudioStyle {
            rate_offset: 2,
            tts_volume: 100,
            pitch_factor: 0.94,
            gain_db: 2.5,
            pause_after: 0.25,
        },
        "sad" => ExpressionAudioStyle {
            rate_offset: -2,
            tts_volume: 82,
            pitch_factor: 0.91,
            gain_db: -2.0,
            pause_after: 0.60,
        },
        "surprised" => ExpressionAudioStyle {
            rate_offset: 2,
            tts_volume: 98,
            pitch_factor: 1.13,
            gain_db: 1.5,
            pause_after: 0.35,
        },
        "happy" => ExpressionAudioStyle {
            rate_offset: 1,
            tts_volume: 95,
            pitch_factor: 1.05,
            gain_db: 0.5,
            pause_after: 0.30,
        },
        "excited" => ExpressionAudioStyle {
            rate_offset: 3,
            tts_volume: 100,
            pitch_factor: 1.10,
            gain_db: 2.0,
            pause_after: 0.20,
        },
        _ => ExpressionAudioStyle {
            rate_offset: 0,
            tts_volume: 92,
            pitch_factor: 1.00,
            gain_db: 0.0,
            pause_after: 0.35,
        },
    }
}

fn map_tanglish_token(lower: &str) -> Option<&'static str> {
    let replacements: &[(&str, &str)] = &[
        // Greetings & polite phrases
        ("vanakkam", "vah-nuk-kum"),
        ("nandri", "nun-dree"),
        ("vaanga", "vaan-gah"),
        ("ponga", "pohn-gah"),
        ("mannichikonga", "mun-nee-chee-kohn-gah"),
        ("sari", "suh-ree"),
        ("seri", "seh-ree"),
        // Questions & pronouns
        ("epdi", "ep-dee"),
        ("eppadi", "ep-pah-dee"),
        ("enna", "en-nah"),
        ("ennachu", "en-naa-choo"),
        ("enga", "en-gah"),
        ("inga", "een-gah"),
        ("anga", "un-gah"),
        ("eppo", "ep-poh"),
        ("yaaru", "yaa-roo"),
        ("yen", "yehn"),
        ("naan", "naan"),
        ("neenga", "neen-gah"),
        ("nee", "nee"),
        ("avan", "uh-vun"),
        ("aval", "uh-vul"),
        ("avanga", "uh-vun-gah"),
        ("namma", "num-mah"),
        ("ellarum", "el-laa-rum"),
        ("ellarukkum", "el-laa-rook-kum"),
        ("ellaathayum", "el-laa-thuh-yoom"),
        ("idhu", "ee-thoo"),
        ("adhu", "uh-thoo"),
        ("edhuva", "eh-thoo-vah"),
        ("edhavadhu", "eh-thaa-vuh-thoo"),
        ("enakkum", "eh-nuk-koom"),
        ("enkitta", "en-keet-tah"),
        ("unkitta", "oon-keet-tah"),
        // Family & casual address
        ("appa", "up-pah"),
        ("amma", "um-mah"),
        ("thambi", "thum-bee"),
        ("thangachi", "thun-gah-chee"),
        ("anna", "un-nah"),
        ("akka", "uk-kah"),
        ("paati", "paa-tee"),
        ("thatha", "thaa-thaa"),
        ("mama", "maa-mah"),
        ("mami", "maa-mee"),
        ("machan", "much-aan"),
        ("machi", "much-ee"),
        ("kanna", "kun-nah"),
        ("pasanga", "puh-sun-gah"),
        ("pa", "pah"),
        ("da", "dah"),
        ("di", "dee"),
        // Kaapi & Kavalai specific verbs & words
        ("innikku", "een-nee-koo"),
        ("innaiku", "een-nai-koo"),
        ("seekirame", "see-kee-ruh-meh"),
        ("kelambitta", "keh-lum-beet-tah"),
        ("kooda", "koo-dah"),
        ("saapidala", "saa-pee-duh-lah"),
        ("kaapi", "kaa-pee"),
        ("aaruthu", "aa-roo-thoo"),
        ("paaru", "paa-roo"),
        ("kudichittu", "koo-dee-cheet-too"),
        ("kudi", "koo-dee"),
        ("innum", "een-noom"),
        ("kattalaya", "kut-tuh-luh-yah"),
        ("kattiduven", "kut-tee-doo-vehn"),
        ("kattanum", "kut-tuh-noom"),
        ("kattiyachu", "kut-tee-yaa-choo"),
        ("dhaan", "thaan"),
        ("anupunen", "uh-noo-poo-nehn"),
        ("anupuna", "uh-noo-poo-nah"),
        ("sonnanga", "sohn-naan-gah"),
        ("sonna", "sohn-nah"),
        ("poittu", "poy-too"),
        ("aagadha", "aa-gaa-thah"),
        ("unmaiya", "oon-mai-yah"),
        ("sollunga", "sohl-loon-gah"),
        ("solla", "sohl-lah"),
        ("sollanum", "sohl-luh-noom"),
        ("sollu", "sohl-loo"),
        ("kaasu", "kaa-soo"),
        ("thirumba", "thee-room-bah"),
        ("ketta", "ket-tah"),
        ("manasukkullaye", "muh-nuh-sook-kool-luh-yeh"),
        ("vechikireenga", "veh-chee-kee-reen-gah"),
        ("poruppu", "poh-roop-poo"),
        ("kashtapada", "kush-tuh-puh-duh"),
        ("koodadhu", "koo-daa-thoo"),
        ("paakuradhu", "paa-koo-ruh-thoo"),
        ("ippo", "eep-poh"),
        ("valandhutta", "vuh-lun-thoot-tah"),
        ("thozh", "thohl"),
        ("evlo", "ev-loh"),
        ("theriyum", "theh-ree-yoom"),
        ("adhaan", "uh-thaan"),
        ("irundhen", "ee-roon-thehn"),
        ("irundhaalum", "ee-roon-thaa-loom"),
        ("paathukalam", "paa-thoo-kuh-laam"),
        ("veedu", "vee-doo"),
        ("bayapadaadha", "buh-yuh-puh-daa-thah"),
        ("venumna", "veh-noom-nah"),
        ("modhalla", "moh-thul-lah"),
        ("nimmadhiya", "neem-muh-thee-yah"),
        // General common verbs & adjectives
        ("irukinga", "ee-roo-keen-gah"),
        ("irukken", "ee-rook-ken"),
        ("irukka", "ee-rook-kah"),
        ("irukku", "ee-rook-koo"),
        ("irukkanum", "ee-rook-kuh-noom"),
        ("irukangala", "ee-roo-kaan-gah-lah"),
        ("aachu", "aa-choo"),
        ("paathu", "paa-thoo"),
        ("paakka", "paak-kah"),
        ("kettaga", "ket-taan-gah"),
        ("kudikka", "koo-deek-kah"),
        ("kudinga", "koo-deen-gah"),
        ("polama", "poh-laa-mah"),
        ("pesitu", "peh-see-too"),
        ("ninnu", "neen-noo"),
        ("panranga", "pun-raan-gah"),
        ("va", "vaa"),
        ("po", "poh"),
        ("nalla", "nul-lah"),
        ("romba", "rom-bah"),
        ("konjam", "kohn-jum"),
        ("aama", "aa-mah"),
        ("illa", "eel-lah"),
        ("illaya", "eel-lah-yah"),
        ("aana", "aa-nah"),
        ("pudhu", "poo-thoo"),
        ("indha", "een-thah"),
        ("andha", "un-thah"),
        ("naal", "naal"),
        ("nimisham", "nee-mee-shum"),
        ("veetla", "veet-lah"),
        ("kadai", "kuh-dai"),
        ("kaathu", "kaa-thoo"),
        ("sooda", "soo-dah"),
        ("azhaga", "uh-zhuh-gah"),
        ("santhoshama", "sun-tho-sha-mah"),
        ("vaasanaiye", "vaa-suh-nai-yeh"),
    ];

    replacements
        .iter()
        .find(|(k, _)| *k == lower)
        .map(|(_, phonetic)| *phonetic)
}

fn map_tanglish_suffix(suffix: &str) -> Option<&'static str> {
    match suffix {
        "la" => Some("lah"),
        "ku" => Some("koo"),
        "nu" => Some("noo"),
        "ya" => Some("yah"),
        "va" => Some("vah"),
        "eh" => Some("eh"),
        "um" => Some("oom"),
        "ngira" => Some("ngee-rah"),
        _ => None,
    }
}

pub fn tanglish_tts_text(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            let trimmed = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'');
            let lower = trimmed.to_ascii_lowercase();

            if let Some(phonetic) = map_tanglish_token(&lower) {
                return word.replacen(trimmed, phonetic, 1);
            }

            // Handle Tanglish hyphenated suffixes like "office-la", "down-nu", "kaapi-ya", "Okay-va"
            if let Some((stem, suffix)) = lower.rsplit_once('-') {
                let mapped_stem = map_tanglish_token(stem).unwrap_or(stem);
                let mapped_suffix = map_tanglish_suffix(suffix).unwrap_or(suffix);
                let joined = format!("{mapped_stem} {mapped_suffix}");
                return word.replacen(trimmed, &joined, 1);
            }

            word.to_string()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

