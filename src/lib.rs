use serde::Serialize;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

const STOP_WORDS: &[&str] = &[
    "a", "about", "above", "after", "again", "against", "all", "am", "an", "and", "any", "are",
    "aren't", "as", "at", "be", "because", "been", "before", "being", "below", "between", "both",
    "but", "by", "can", "can't", "cannot", "could", "couldn't", "did", "didn't", "do", "does",
    "doesn't", "doing", "don't", "down", "during", "each", "few", "for", "from", "further", "get",
    "got", "had", "hadn't", "has", "hasn't", "have", "haven't", "having", "he", "he'd", "he'll",
    "he's", "her", "here", "here's", "hers", "herself", "him", "himself", "his", "how", "how's",
    "i", "i'd", "i'll", "i'm", "i've", "if", "in", "into", "is", "isn't", "it", "it's", "its",
    "itself", "just", "let's", "like", "me", "might", "more", "most", "mustn't", "my", "myself",
    "no", "nor", "not", "now", "of", "off", "on", "once", "only", "or", "other", "ought", "our",
    "ours", "ourselves", "out", "over", "own", "per", "same", "shall", "shan't", "she", "she'd",
    "she'll", "she's", "should", "shouldn't", "so", "some", "such", "than", "that", "that's",
    "the", "their", "theirs", "them", "themselves", "then", "there", "there's", "these", "they",
    "they'd", "they'll", "they're", "they've", "this", "those", "through", "to", "too", "under",
    "until", "up", "us", "very", "was", "wasn't", "we", "we'd", "we'll", "we're", "we've",
    "were", "weren't", "what", "what's", "when", "when's", "where", "where's", "which", "while",
    "who", "who's", "whom", "why", "why's", "will", "with", "won't", "would", "wouldn't", "you",
    "you'd", "you'll", "you're", "you've", "your", "yours", "yourself", "yourselves",
];

const PASSIVE_HELPERS: &[&str] = &["was", "were", "been", "being", "is", "are", "am", "be"];

#[derive(Serialize)]
struct AnalysisResult {
    word_count: usize,
    sentence_count: usize,
    paragraph_count: usize,
    avg_sentence_length: f64,
    avg_word_length: f64,
    syllable_count: usize,
    reading_time_seconds: usize,
    flesch_reading_ease: f64,
    flesch_kincaid_grade: f64,
    gunning_fog: f64,
    coleman_liau: f64,
    ari: f64,
    vocabulary_richness: f64,
    passive_voice_count: usize,
    adverb_count: usize,
    sentence_variety: f64,
    top_words: Vec<(String, usize)>,
    grade_label: String,
    reading_level: String,
    sentence_lengths: Vec<usize>,
}

fn count_syllables(word: &str) -> usize {
    let w = word.to_lowercase();
    if w.len() <= 2 {
        return 1;
    }
    let chars: Vec<char> = w.chars().collect();
    let len = chars.len();
    let mut count: usize = 0;
    let mut prev_vowel = false;
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];

    for (i, &ch) in chars.iter().enumerate() {
        let is_vowel = vowels.contains(&ch);
        if is_vowel && !prev_vowel {
            count += 1;
        }
        prev_vowel = is_vowel;

        // silent e at end
        if i == len - 1 && ch == 'e' && count > 1 {
            count -= 1;
        }
    }

    // common suffixes that add syllables
    if w.ends_with("le") && len > 2 && !vowels.contains(&chars[len - 3]) {
        count += 1;
    }
    if w.ends_with("tion") || w.ends_with("sion") {
        // already counted, but make sure at least 1
    }

    count.max(1)
}

fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        current.push(ch);
        if ch == '.' || ch == '!' || ch == '?' {
            let trimmed = current.trim().to_string();
            if !trimmed.is_empty() {
                let word_count = trimmed.split_whitespace().count();
                if word_count >= 2 {
                    sentences.push(trimmed);
                }
            }
            current = String::new();
        }
    }

    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() {
        let word_count = trimmed.split_whitespace().count();
        if word_count >= 3 {
            sentences.push(trimmed);
        }
    }

    sentences
}

fn extract_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphabetic() && c != '\'')
        .filter(|w| !w.is_empty() && w.len() > 0)
        .map(|w| w.to_lowercase())
        .collect()
}

fn is_likely_past_participle(word: &str) -> bool {
    let w = word.to_lowercase();
    w.ends_with("ed") || w.ends_with("en") || w.ends_with("wn") || w.ends_with("nt")
        || w == "made" || w == "done" || w == "gone" || w == "said" || w == "told"
        || w == "found" || w == "given" || w == "taken" || w == "seen" || w == "known"
        || w == "left" || w == "built" || w == "set" || w == "put" || w == "kept"
        || w == "brought" || w == "thought" || w == "caught" || w == "taught"
}

fn count_passive_voice(text: &str) -> usize {
    let words = extract_words(text);
    let mut count = 0;
    for i in 0..words.len().saturating_sub(1) {
        if PASSIVE_HELPERS.contains(&words[i].as_str()) && is_likely_past_participle(&words[i + 1])
        {
            count += 1;
        }
    }
    count
}

fn grade_to_label(grade: f64) -> (String, String) {
    let label = if grade < 1.0 {
        "Kindergarten".to_string()
    } else if grade < 6.0 {
        format!("{}th Grade", grade.round() as i32)
    } else if grade < 7.0 {
        "6th Grade".to_string()
    } else if grade < 8.0 {
        "7th Grade".to_string()
    } else if grade < 9.0 {
        "8th Grade".to_string()
    } else if grade < 10.0 {
        "9th Grade".to_string()
    } else if grade < 13.0 {
        "High School".to_string()
    } else if grade < 17.0 {
        "College".to_string()
    } else {
        "Graduate".to_string()
    };

    let level = if grade < 6.0 {
        "Easy".to_string()
    } else if grade < 10.0 {
        "Standard".to_string()
    } else if grade < 14.0 {
        "Advanced".to_string()
    } else {
        "Expert".to_string()
    };

    (label, level)
}

#[wasm_bindgen]
pub fn analyze_text(text: &str) -> String {
    if text.trim().is_empty() {
        return serde_json::to_string(&AnalysisResult {
            word_count: 0,
            sentence_count: 0,
            paragraph_count: 0,
            avg_sentence_length: 0.0,
            avg_word_length: 0.0,
            syllable_count: 0,
            reading_time_seconds: 0,
            flesch_reading_ease: 0.0,
            flesch_kincaid_grade: 0.0,
            gunning_fog: 0.0,
            coleman_liau: 0.0,
            ari: 0.0,
            vocabulary_richness: 0.0,
            passive_voice_count: 0,
            adverb_count: 0,
            sentence_variety: 0.0,
            top_words: Vec::new(),
            grade_label: "N/A".to_string(),
            reading_level: "N/A".to_string(),
            sentence_lengths: Vec::new(),
        })
        .unwrap_or_default();
    }

    let words = extract_words(text);
    let word_count = words.len();
    let sentences = split_sentences(text);
    let sentence_count = sentences.len().max(1);
    let paragraph_count = text
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .count()
        .max(1);

    let total_syllables: usize = words.iter().map(|w| count_syllables(w)).sum();
    let total_chars: usize = words.iter().map(|w| w.len()).sum();
    let avg_sentence_length = word_count as f64 / sentence_count as f64;
    let avg_word_length = if word_count > 0 {
        total_chars as f64 / word_count as f64
    } else {
        0.0
    };

    // Sentence lengths for variety calc
    let sentence_lengths: Vec<usize> = sentences
        .iter()
        .map(|s| s.split_whitespace().count())
        .collect();

    let sentence_variety = if sentence_lengths.len() > 1 {
        let mean = sentence_lengths.iter().sum::<usize>() as f64 / sentence_lengths.len() as f64;
        let variance = sentence_lengths
            .iter()
            .map(|&l| {
                let diff = l as f64 - mean;
                diff * diff
            })
            .sum::<f64>()
            / sentence_lengths.len() as f64;
        let std_dev = variance.sqrt();
        // Normalize: higher std_dev = more variety, cap at 1.0
        (std_dev / mean).min(1.0)
    } else {
        0.0
    };

    // Complex words (3+ syllables)
    let complex_word_count = words
        .iter()
        .filter(|w| count_syllables(w) >= 3)
        .count();

    // Readability formulas
    let asl = avg_sentence_length;
    let asw = total_syllables as f64 / word_count.max(1) as f64;
    let flesch_reading_ease = 206.835 - 1.015 * asl - 84.6 * asw;
    let flesch_kincaid_grade = 0.39 * asl + 11.8 * asw - 15.59;

    let pcw = complex_word_count as f64 / word_count.max(1) as f64 * 100.0;
    let gunning_fog = 0.4 * (asl + pcw);

    let l = total_chars as f64 / word_count.max(1) as f64 * 100.0;
    let s = sentence_count as f64 / word_count.max(1) as f64 * 100.0;
    let coleman_liau = 0.0588 * l - 0.296 * s - 15.8;

    let ari = 4.71 * (total_chars as f64 / word_count.max(1) as f64)
        + 0.5 * (word_count as f64 / sentence_count as f64)
        - 21.43;

    // Vocabulary richness (type-token ratio)
    let unique_words: std::collections::HashSet<&str> =
        words.iter().map(|w| w.as_str()).collect();
    let vocabulary_richness = if word_count > 0 {
        unique_words.len() as f64 / word_count as f64
    } else {
        0.0
    };

    // Passive voice
    let passive_voice_count = count_passive_voice(text);

    // Adverb count
    let adverb_count = words
        .iter()
        .filter(|w| w.ends_with("ly") && w.len() > 3)
        .count();

    // Word frequency (excluding stop words)
    let mut freq: HashMap<String, usize> = HashMap::new();
    for w in &words {
        if w.len() > 2 && !STOP_WORDS.contains(&w.as_str()) {
            *freq.entry(w.clone()).or_insert(0) += 1;
        }
    }
    let mut top_words: Vec<(String, usize)> = freq.into_iter().collect();
    top_words.sort_by(|a, b| b.1.cmp(&a.1));
    top_words.truncate(10);

    let reading_time_seconds = (word_count as f64 / 238.0 * 60.0) as usize;

    let avg_grade =
        (flesch_kincaid_grade + gunning_fog + coleman_liau + ari) / 4.0;
    let (grade_label, reading_level) = grade_to_label(avg_grade.max(0.0));

    let result = AnalysisResult {
        word_count,
        sentence_count,
        paragraph_count,
        avg_sentence_length: (asl * 10.0).round() / 10.0,
        avg_word_length: (avg_word_length * 10.0).round() / 10.0,
        syllable_count: total_syllables,
        reading_time_seconds,
        flesch_reading_ease: (flesch_reading_ease * 10.0).round() / 10.0,
        flesch_kincaid_grade: (flesch_kincaid_grade.max(0.0) * 10.0).round() / 10.0,
        gunning_fog: (gunning_fog.max(0.0) * 10.0).round() / 10.0,
        coleman_liau: (coleman_liau.max(0.0) * 10.0).round() / 10.0,
        ari: (ari.max(0.0) * 10.0).round() / 10.0,
        vocabulary_richness: (vocabulary_richness * 100.0).round() / 100.0,
        passive_voice_count,
        adverb_count,
        sentence_variety: (sentence_variety * 100.0).round() / 100.0,
        top_words,
        grade_label,
        reading_level,
        sentence_lengths,
    };

    serde_json::to_string(&result).unwrap_or_default()
}
