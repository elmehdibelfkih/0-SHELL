use crate::lexer::token::WordPart;
use crate::util::env::Env;

pub fn expand_word(parts: &[WordPart], env: &Env) -> String {
    let mut result = String::new();
    for part in parts {
        match part {
            WordPart::Literal(s) => result.push_str(s),
            WordPart::SingleQuoted(s) => result.push_str(s),
            WordPart::DoubleQuoted(s) => result.push_str(&expand_vars(s, env)),
            WordPart::Variable(name) => {
                result.push_str(env.get(name).map(String::as_str).unwrap_or(""))
            }
        }
    }
    result
}

pub fn expand_words(words: &[Vec<WordPart>], env: &Env) -> Vec<String> {
    words.iter().map(|w| expand_word(w, env)).collect()
}

fn expand_vars(s: &str, env: &Env) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch != '$' {
            result.push(ch);
            continue;
        }
        match chars.peek() {
            Some(&'{') => {
                chars.next();
                let name: String = chars.by_ref().take_while(|&c| c != '}').collect();
                result.push_str(env.get(&name).map(String::as_str).unwrap_or(""));
            }
            Some(&c) if c.is_alphanumeric() || c == '_' => {
                chars.next();
                let name: String = std::iter::once(c)
                    .chain(chars.by_ref().take_while(|&c| c.is_alphanumeric() || c == '_'))
                    .collect();
                result.push_str(env.get(&name).map(String::as_str).unwrap_or(""));
            }
            _ => result.push('$'),
        }
    }
    result
}
