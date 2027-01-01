use seek::common::search;

#[test]
fn search_empty_string() {
    let result = search("", "hello world", false);

    assert_eq!(result.len(), 1);
}

#[test]
fn search_white_space() {
    let result = search(" ", "Goodbye, world", false);

    assert_eq!(result.len(), 1);
}

#[test]
fn search_english_pattern() {
    let result = search("Lorem", "Lorem ipsum dolor sit amet", false);

    assert_eq!(result.len(), 1);
}

#[test]
fn search_ignore_case() {
    let result = search("Hard", "Rust is easy to learn but hard to master", true);

    assert_eq!(result.len(), 1);
}

#[test]
fn search_non_english_pattern() {
    let result = search(
        "ès",
        "Dès Noël, où un zéphyr haï me vêt de glaçons würmiens, je dîne d’exquis rôtis de bœuf au kir, à l’aÿ d’âge mûr, & cætera !",
        false,
    );

    assert_eq!(result.len(), 1);
}
