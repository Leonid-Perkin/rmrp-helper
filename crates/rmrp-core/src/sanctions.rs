//! Conservative, opt-in extraction from the Russian legal texts in `rmrp_data.json`.

use crate::Sanction;

/// A preliminary reading for manual review, alongside the exact input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanctionPreview<'a> {
    pub source: &'a str,
    pub sanction: Sanction,
}

/// Read a sanction clause manually isolated from the article's `text`. This
/// function does not extract a clause from free prose, even if a dash precedes
/// “наказывается”. Do not substitute the dataset's `punishment` for the text:
/// that field can be truncated or contain only the first part's sanction.
///
/// Recognizes exact years of imprisonment and exact amounts in rubles, plus
/// explicit `или` / `либо` choices between independently worded sanctions.
/// The returned duration unit keeps the source form (`год`, `года`, `лет`);
/// rubles are normalized to `руб.`. Dotted amounts require matching written-out
/// amounts in the same clause. Every branch of a choice must match a complete
/// measure: a few fixed, unsupported forms can be `Unparsed` branches, but an
/// ambiguous branch leaves the whole clause `Unparsed`. Empty input is `Unknown`.
/// СПРП stars are source annotations, never durations.
///
/// Every result, including one with exact values, requires manual review.
/// This does not determine applicability, combined penalties, caps, or bail.
pub fn parse_sanction(source: &str) -> SanctionPreview<'_> {
    let tokens = tokenize(source);
    let sanction = if tokens.is_empty() {
        Sanction::Unknown
    } else {
        read_clause(source, &tokens).unwrap_or_else(|| Sanction::Unparsed(source.to_owned()))
    };
    SanctionPreview { source, sanction }
}

#[derive(Debug)]
struct Token {
    start: usize,
    end: usize,
    text: String,
}

fn tokenize(source: &str) -> Vec<Token> {
    let mut chars = source.char_indices().peekable();
    let mut tokens = Vec::new();
    while let Some((start, ch)) = chars.next() {
        // The forum export uses zero-width spaces after list items and dashes.
        if ch.is_whitespace() || ch == '\u{200b}' {
            continue;
        }
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let mut end = start + ch.len_utf8();
        if word(ch) {
            while let Some((p, c)) = chars.next_if(|&(_, c)| word(c)) {
                end = p + c.len_utf8();
            }
        }
        tokens.push(Token {
            start,
            end,
            text: source[start..end].to_lowercase(),
        });
    }
    tokens
}

fn without_prefix<'a>(tokens: &'a [Token], prefix: &[&str]) -> Option<&'a [Token]> {
    (tokens.len() >= prefix.len() && tokens.iter().zip(prefix).all(|(t, p)| t.text == *p))
        .then(|| &tokens[prefix.len()..])
}

fn without_end<'a>(tokens: &'a [Token], end: &str) -> &'a [Token] {
    match tokens.split_last() {
        Some((last, rest)) if last.text == end => rest,
        _ => tokens,
    }
}

fn excerpt<'a>(source: &'a str, tokens: &[Token]) -> &'a str {
    match (tokens.first(), tokens.last()) {
        (Some(first), Some(last)) => &source[first.start..last.end],
        _ => "",
    }
}

fn read_clause(source: &str, tokens: &[Token]) -> Option<Sanction> {
    let head = match tokens.split_first() {
        Some((first, rest)) if matches!(first.text.as_str(), "-" | "–" | "—") => rest,
        _ => tokens,
    };
    let clause = without_prefix(head, &["наказывается"])
        .or_else(|| without_prefix(head, &["наказываются"]))
        .or_else(|| without_prefix(head, &["влечет", "наложение"]))
        .or_else(|| without_prefix(head, &["влечёт", "наложение"]))
        .unwrap_or(tokens);
    let clause = without_end(clause, ".");
    let mut branches = clause
        .split(|t| matches!(t.text.as_str(), "или" | "либо"))
        .peekable();
    let first = branches.next()?;
    if branches.peek().is_none() {
        return read_exact(source, first);
    }
    // Every branch must consume its entire token slice. A measure prefix alone
    // cannot tell whether “или” joins sanctions or text in an explanation.
    let mut result = vec![read_branch(source, without_end(first, ","))?];
    while let Some(branch) = branches.next() {
        let branch = if branches.peek().is_some() {
            without_end(branch, ",")
        } else {
            branch
        };
        result.push(read_branch(source, branch)?);
    }
    Some(Sanction::Alternatives(result))
}

fn fine_body(tokens: &[Token]) -> Option<&[Token]> {
    [
        &["штрафом"][..],
        &["штраф"],
        &["административного", "штрафа"],
        &["административный", "штраф"],
    ]
    .iter()
    .find_map(|prefix| without_prefix(tokens, prefix))
}

fn detention_body(tokens: &[Token]) -> Option<&[Token]> {
    without_prefix(tokens, &["лишением", "свободы"])
        .or_else(|| without_prefix(tokens, &["лишение", "свободы"]))
}

fn read_branch(source: &str, tokens: &[Token]) -> Option<Sanction> {
    read_exact(source, tokens).or_else(|| {
        [
            &[
                "лишение",
                "права",
                "на",
                "управление",
                "транспортным",
                "средством",
            ][..],
            &["предупреждение"],
            &["предупреждением"],
        ]
        .iter()
        .any(|form| without_prefix(tokens, form).is_some_and(<[Token]>::is_empty))
        .then(|| Sanction::Unparsed(excerpt(source, tokens).to_owned()))
    })
}

fn read_exact(source: &str, tokens: &[Token]) -> Option<Sanction> {
    if let Some(body) = fine_body(tokens) {
        let body = without_prefix(body, &["в", "размере"])
            .or_else(|| without_prefix(body, &[":"]))
            .unwrap_or(body);
        let (currency, value) = body.split_last()?;
        let value = match currency.text.as_str() {
            "руб" | "рубль" | "рубля" | "рублей" | "₽" => value,
            "." if value.last()?.text == "руб" => &value[..value.len() - 1],
            _ => return None,
        };
        let amount = if let Some(open) = value.iter().position(|t| t.text == "(") {
            let (close, digits) = value[open + 1..].split_last()?;
            if close.text != ")" {
                return None;
            }
            digits_amount(source, digits, Some(words_amount(&value[..open])?))?
        } else {
            digits_amount(source, value, None).or_else(|| words_amount(value))?
        };
        return Some(Sanction::Fine {
            amount,
            currency: "руб.".into(),
        });
    }

    let body = detention_body(tokens)?;
    let body = without_prefix(body, &["на", "срок"])
        .or_else(|| without_prefix(body, &["сроком", "на"]))
        .or_else(|| without_prefix(body, &["сроком"]))
        .or_else(|| without_prefix(body, &["на"]))?;
    let body = without_prefix(body, &["в"]).unwrap_or(body);
    let (value, annotation) = match body.iter().position(|t| t.text == "(") {
        Some(i) => (&body[..i], &body[i..]),
        None => (body, &body[body.len()..]),
    };
    if !annotation.is_empty() {
        let stars = without_prefix(annotation, &["(", "спрп", "«"])?;
        let (close, stars) = stars.split_last()?;
        let (quote, stars) = stars.split_last()?;
        if close.text != ")"
            || quote.text != "»"
            || stars.is_empty()
            || stars.iter().any(|t| t.text != "★")
        {
            return None;
        }
    }
    let (unit, number) = value.split_last()?;
    if !matches!(unit.text.as_str(), "год" | "года" | "лет") {
        return None;
    }
    let duration = match number {
        [token] if digits(token) => token.text.parse().ok(),
        _ => under_thousand(number),
    }
    .filter(|&n| n > 0)?;
    Some(Sanction::Detention {
        duration,
        unit: unit.text.clone(),
    })
}

fn digits(token: &Token) -> bool {
    token.text.bytes().all(|b| b.is_ascii_digit())
}

fn digits_amount(source: &str, tokens: &[Token], confirmed_by: Option<u64>) -> Option<u64> {
    let (first, mut rest) = tokens.split_first()?;
    if !digits(first) {
        return None;
    }
    let mut value: u64 = first.text.parse().ok()?;
    if !rest.is_empty() && (first.text.len() > 3 || first.text.starts_with('0')) {
        return None;
    }
    let dotted = rest.first().is_some_and(|t| t.text == ".");
    if dotted && confirmed_by.is_none() {
        return None;
    }
    let mut end = first.end;
    while let Some((next, tail)) = rest.split_first() {
        let (group, tail) = if dotted {
            let (group, tail) = tail.split_first()?;
            if next.text != "." || next.start != end || next.end != group.start {
                return None;
            }
            (group, tail)
        } else {
            let gap = &source[end..next.start];
            if gap.is_empty()
                || !gap
                    .chars()
                    .all(|c| matches!(c, ' ' | '\u{a0}' | '\u{202f}'))
            {
                return None;
            }
            (next, tail)
        };
        if group.text.len() != 3 || !digits(group) {
            return None;
        }
        value = value
            .checked_mul(1000)?
            .checked_add(group.text.parse().ok()?)?;
        end = group.end;
        rest = tail;
    }
    (value > 0 && confirmed_by.is_none_or(|written| written == value)).then_some(value)
}

fn words_amount(tokens: &[Token]) -> Option<u64> {
    let (mut value, mut start, mut prev_scale) = (0, 0, u64::MAX);
    for (i, token) in tokens.iter().enumerate() {
        let scale = match token.text.as_str() {
            "тысяча" | "тысячу" | "тысячи" | "тысяч" => 1_000,
            "миллион" | "миллиона" | "миллионов" => 1_000_000,
            _ => continue,
        };
        if scale >= prev_scale {
            return None;
        }
        value += under_thousand(&tokens[start..i])? * scale;
        start = i + 1;
        prev_scale = scale;
    }
    if start < tokens.len() {
        value += under_thousand(&tokens[start..])?;
    }
    (value > 0).then_some(value)
}

fn under_thousand(tokens: &[Token]) -> Option<u64> {
    let (mut value, mut limit) = (0, 1000);
    for token in tokens {
        let n = match token.text.as_str() {
            "один" | "одна" | "одну" | "одного" | "одной" => 1,
            "два" | "две" | "двух" => 2,
            "три" | "трех" | "трёх" => 3,
            "четыре" | "четырех" | "четырёх" => 4,
            "пять" | "пяти" => 5,
            "шесть" | "шести" => 6,
            "семь" | "семи" => 7,
            "восемь" | "восьми" => 8,
            "девять" | "девяти" => 9,
            "десять" | "десяти" => 10,
            "одиннадцать" | "одиннадцати" => 11,
            "двенадцать" | "двенадцати" => 12,
            "тринадцать" | "тринадцати" => 13,
            "четырнадцать" | "четырнадцати" => 14,
            "пятнадцать" | "пятнадцати" => 15,
            "шестнадцать" | "шестнадцати" => 16,
            "семнадцать" | "семнадцати" => 17,
            "восемнадцать" | "восемнадцати" => 18,
            "девятнадцать" | "девятнадцати" => 19,
            "двадцать" | "двадцати" => 20,
            "тридцать" | "тридцати" => 30,
            "сорок" | "сорока" => 40,
            "пятьдесят" | "пятидесяти" => 50,
            "шестьдесят" | "шестидесяти" => 60,
            "семьдесят" | "семидесяти" => 70,
            "восемьдесят" | "восьмидесяти" => 80,
            "девяносто" | "девяноста" => 90,
            "сто" | "ста" => 100,
            "двести" | "двухсот" => 200,
            "триста" | "трехсот" | "трёхсот" | "трехста" => 300,
            "четыреста" | "четырехсот" | "четырёхсот" => 400,
            "пятьсот" | "пятисот" | "пятиста" => 500,
            "шестьсот" | "шестисот" => 600,
            "семьсот" | "семисот" | "семиста" => 700,
            "восемьсот" | "восьмисот" | "восьмиста" => 800,
            "девятьсот" | "девятисот" => 900,
            _ => return None,
        };
        if n >= limit {
            return None;
        }
        limit = match n {
            100.. => 100,
            20.. => 10,
            _ => 0,
        };
        value += n;
    }
    (value > 0).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn years(duration: u64) -> Sanction {
        Sanction::Detention {
            duration,
            unit: "лет".into(),
        }
    }

    fn rubles(amount: u64) -> Sanction {
        Sanction::Fine {
            amount,
            currency: "руб.".into(),
        }
    }

    fn assert_unparsed(source: &str) {
        let preview = parse_sanction(source);
        assert_eq!(preview.source, source);
        assert_eq!(preview.sanction, Sanction::Unparsed(source.to_owned()));
    }

    #[test]
    fn criminal_code_39_uses_the_actual_four_years_not_stars_or_legacy_table() {
        // Full text of uk_rf_39 in rmrp_data.json.
        let text = "Угроза убийством или причинением тяжкого вреда здоровью, если имелись основания опасаться осуществления этой угрозы, –наказывается лишением свободы на срок четырех лет (СПРП «★★★»).";
        assert_unparsed(text);
        let clause = "–наказывается лишением свободы на срок четырех лет (СПРП «★★★»).";
        assert!(text.ends_with(clause));
        assert_eq!(
            parse_sanction(clause),
            SanctionPreview {
                source: clause,
                sanction: years(4),
            }
        );
    }

    #[test]
    fn parses_whole_numbers_not_substrings() {
        for (number, expected) in [
            ("10", 10),
            ("15", 15),
            ("20", 20),
            ("десяти", 10),     // УК ст. 71
            ("пятнадцати", 15), // УК ст. 69
            ("двадцати", 20),
            ("шесть", 6), // УК ст. 82 (non-genitive numeral)
            ("трёх", 3),  // УК ст. 52
            ("двадцати пяти", 25),
        ] {
            let text =
                format!("наказывается лишением свободы на срок {number} лет (СПРП «★★★★★★»).");
            assert_eq!(parse_sanction(&text).sanction, years(expected), "{text}");
        }
        assert_eq!(
            parse_sanction("Лишение свободы на срок в два года (СПРП «★»)").sanction,
            Sanction::Detention {
                duration: 2,
                unit: "года".into(),
            }
        );
    }

    #[test]
    fn criminal_code_43_keeps_both_choices_and_does_not_repair_truncated_punishment() {
        let text = "Незаконное проникновение в жилище, совершенное против воли проживающего в нем лица, –наказывается штрафом в размере двадцати тысяч (20.000) рублей, либо лишением свободы на срок трех лет (СПРП «★★»).";
        assert_unparsed(text);
        let clause = "–наказывается штрафом в размере двадцати тысяч (20.000) рублей, либо лишением свободы на срок трех лет (СПРП «★★»).";
        assert!(text.ends_with(clause));
        let preview = parse_sanction(clause);
        assert_eq!(preview.source, clause);
        assert_eq!(
            preview.sanction,
            Sanction::Alternatives(vec![rubles(20_000), years(3)])
        );
        assert_unparsed("наказывается штрафом в размере двадцати тысяч (20");
    }

    #[test]
    fn administrative_code_9_2_keeps_unsupported_choice_in_original_words() {
        let text = "Непредоставление по требованию сотрудника Государственной инспекции безопасности дорожного движения (далее - ГИБДД) документов, предусмотренных правилами дорожного движения (см. статья 2.1 ПДД), -влечет наложение административного штрафа в размере пятьдесят тысяч (50.000) рублей, или лишение права на управление транспортным средством.";
        assert_unparsed(text);
        let clause = "-влечет наложение административного штрафа в размере пятьдесят тысяч (50.000) рублей, или лишение права на управление транспортным средством.";
        assert!(text.ends_with(clause));
        assert_eq!(
            parse_sanction(clause).sanction,
            Sanction::Alternatives(vec![
                rubles(50_000),
                Sanction::Unparsed("лишение права на управление транспортным средством".into()),
            ])
        );
    }

    #[test]
    fn choices_with_unrecognized_branch_syntax_are_kept_as_one_excerpt() {
        // Sanction clause from КоАП ст. 8.1.
        let fine = "административного штрафа в размере от десяти тысяч (10.000) до тридцати тысяч (30.000) рублей";
        let arrest = "административного ареста на срок семи суток (СПРП «★»)";
        assert_unparsed(&format!("влечет наложение {fine}, либо {arrest}."));
        assert_unparsed(&format!("штраф 100 рублей либо {arrest}."));
        assert_eq!(
            parse_sanction("предупреждение или штраф 100 рублей").sanction,
            Sanction::Alternatives(vec![
                Sanction::Unparsed("предупреждение".into()),
                rubles(100)
            ])
        );
    }

    #[test]
    fn reads_grouped_numbers_and_russian_words_for_exact_fines() {
        for (text, expected) in [
            ("Штраф: 20\u{a0}000 ₽", 20_000),
            ("штраф 20\u{202f}000 руб.", 20_000),
            ("штраф 20000 рублей", 20_000),
            ("штраф в размере тридцати пяти тысяч рублей", 35_000),
            (
                "штрафом в размере одного миллиона двухсот пятидесяти тысяч (\n\n1.250.000) рублей",
                1_250_000, // УК ст. 80.4
            ),
            ("штраф 18 446 744 073 709 551 615 руб.", u64::MAX),
        ] {
            assert_eq!(parse_sanction(text).sanction, rubles(expected), "{text}");
        }
    }

    #[test]
    fn does_not_confuse_numbers_in_disposition_with_sanctions() {
        // УК ст. 67.1: monetary values here describe the offence, not the sanction.
        let text = "67.1. Неуплата или отказ от уплаты штрафа лицом, если штраф или сумма штрафов не превышает и не составляет тридцати тысяч (30.000) рублей, –наказывается лишением свободы на срок трех лет (СПРП «★★★»).";
        assert_unparsed(text);
        let clause = "–наказывается лишением свободы на срок трех лет (СПРП «★★★»).";
        assert!(text.ends_with(clause));
        assert_eq!(parse_sanction(clause).sanction, years(3));
        assert_unparsed("Освобождение адвокатом под залог допускается, если общий срок отбывания наказания лица составляет не более 8 лет.");
        assert_unparsed(
            "Освобождение под залог допускается в размере двадцати тысяч (20.000) рублей.",
        );
        assert_unparsed("Угроза не наказывается лишением свободы на срок 15 лет.");
        assert_unparsed("Комментарий «— наказывается лишением свободы на срок 15 лет");
    }

    #[test]
    fn does_not_pick_the_first_sanction_from_a_multi_part_article() {
        // Both sanctions from УК ст. 37 (the first one is also in `punishment`).
        assert_unparsed(concat!(
            "37.1. Убийство, то есть умышленное причинение смерти другому человеку, –наказывается лишением свободы на срок семи лет (СПРП «★★★★»).\n\n",
            "37.2. Убийство:\n• а) двух или более лиц;​\nб) лица или его близких в связи с осуществлением данным лицом служебной деятельности или выполнением общественного долга;​\n",
            "в) по мотивам политической, идеологической, расовой, национальной или религиозной ненависти или вражды либо по мотивам ненависти или вражды в отношении какой-либо социальной группы, –​\n",
            "наказывается лишением свободы на срок восьми лет (СПРП «★★★★»)."
        ));
    }

    #[test]
    fn never_picks_a_bound_or_converts_stars_to_years() {
        assert_eq!(parse_sanction(" \n\t").sanction, Sanction::Unknown);
        for text in [
            "  (СПРП «★★★»)\n",
            "наказывается лишением свободы (СПРП «★★»)",
            "наказывается лишением свободы от трёх до семи лет (СПРП «★★★»)", // УК ст. 77.3
            "наказывается штрафом в размере от двухсот пятидесяти тысяч (250.000) рублей до пятисот тысяч (500.000) рублей.", // УК ст. 92.1
            "лишение свободы на срок до 20 лет",
            "лишение свободы на срок свыше 15 лет",
            "лишение свободы на срок 10–20 лет",
            "административный арест на срок четырнадцати суток (СПРП «★★»)",
        ] {
            assert_unparsed(text);
        }
    }

    #[test]
    fn malformed_or_qualified_values_are_not_reduced_to_a_number() {
        for text in [
            "штраф в размере двадцати тысяч (30.000) рублей",
            "штраф 20.00 рублей",
            "штраф 20,000 рублей",
            "штраф 20\n000 рублей",
            "штраф 20.000 000 рублей",
            "штраф 18 446 744 073 709 551 616 руб.",
            "штраф 20 без указания валюты",
            "штраф -20 рублей",
            "штраф 0 рублей",
            "штраф 20 рублей или более",
            "штраф 20 рублей и лишение свободы на срок 15 лет",
            "штраф 20 рублей и лишение свободы на срок 15 лет или штраф 200 рублей",
            "штраф 20 рублей, если есть условия или лишение свободы на срок 15 лет",
            "штраф 20 рублей. Примечание: срок не определён или лишение свободы на срок 15 лет",
            "лишение свободы на срок 10 лет (срок может быть продлён)",
            "лишение свободы на срок десяти пяти лет",
        ] {
            assert_unparsed(text);
        }
    }

    #[test]
    fn a_dash_does_not_make_arbitrary_prose_a_sanction_clause() {
        for text in [
            "В этой статье запрещено писать — наказывается штрафом 100 рублей.",
            "В этой статье запрещено писать, — наказывается штрафом 100 рублей.",
            "В этой статье запрещено писать “— наказывается штрафом 100 рублей.",
            "В этой статье запрещено писать \"— наказывается штрафом 100 рублей.",
        ] {
            assert_unparsed(text);
        }
    }

    #[test]
    fn different_sanction_predicates_do_not_hide_a_multi_part_article() {
        assert_unparsed(concat!(
            "37.1. Деяние А влечёт лишение свободы на срок 7 лет.\n",
            "37.2. Деяние Б — наказывается лишением свободы на срок 8 лет."
        ));
    }

    #[test]
    fn an_or_in_the_explanation_does_not_create_a_sanction_choice() {
        assert_unparsed("Штраф 100 рублей применяется взамен следующих мер: предупреждение или лишение свободы на срок 5 лет.");
        assert_unparsed("Штраф 100 рублей не применяется взамен предупреждения или лишения свободы на срок 5 лет.");
        assert_unparsed(
            "Штраф 100 рублей заменяет предупреждение или лишение свободы на срок 5 лет.",
        );
    }

    #[test]
    fn dots_in_a_fine_need_matching_words() {
        assert_unparsed("Штраф 20.500 рублей");
        assert_unparsed("Штраф 1.000.000 рублей или лишение свободы на срок 3 года");
        assert_eq!(
            parse_sanction("Штраф в размере двадцати тысяч пятисот (20.500) рублей").sanction,
            rubles(20_500)
        );
    }
}
