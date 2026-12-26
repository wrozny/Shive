//! Prompt templates offered to MCP clients. Their text is Polish because the owner reads
//! and edits them in the chat; everything else in the repository is English.

use serde_json::{Value, json};

pub fn definitions() -> Value {
    json!([
        {
            "name": "plan",
            "title": "Zaplanuj drogę",
            "description": "Rozpisz cel na zadania na tablicy Shive",
            "arguments": [{ "name": "goal", "description": "Co chcesz osiągnąć", "required": true }]
        },
        {
            "name": "next",
            "title": "Weź następne zadanie",
            "description": "Nadrób kontekst i wykonaj kolejne zadanie",
            "arguments": [{ "name": "area", "description": "Obszar, np. ui (opcjonalnie)", "required": false }]
        },
        {
            "name": "digest",
            "title": "Podsumuj zrobione",
            "description": "Zwiń wyniki ukończonych zadań w krótkie podsumowania obszarów"
        }
    ])
}

pub fn render(name: &str, arguments: &Value) -> Option<String> {
    let argument = |key: &str| arguments[key].as_str().unwrap_or_default().trim().to_owned();
    Some(match name {
        "plan" => format!(
            "Zaplanuj na tablicy Shive drogę do celu: {}\n\n\
             1. Wywołaj `brief` i potraktuj notatki właściciela jako wiążące.\n\
             2. Sprawdź w kodzie tylko to, czego nie wyjaśnia `brief`.\n\
             3. Podziel cel na małe zadania, z których każde da się skończyć i sprawdzić osobno. Ułóż je w kolejności wykonania.\n\
             4. W opisie zadania podaj: po co, co ma powstać, gdzie w projekcie i po czym poznać, że jest gotowe. Używaj istniejących obszarów.\n\
             5. Dodaj wszystkie jednym wywołaniem `add_tasks`. Nie zaczynaj ich wykonywać.\n\n\
             Na koniec pokaż mi krótką listę zadań i wypisz decyzje, które powinienem potwierdzić.",
            argument("goal")
        ),
        "next" => {
            let area = argument("area");
            let call = if area.is_empty() { "`brief`".to_owned() } else { format!("`brief` z area=\"{area}\"") };
            format!(
                "Wykonaj następne zadanie z tablicy Shive.\n\n\
                 1. Wywołaj {call}. Notatki właściciela są wiążące.\n\
                 2. Najpierw weź zadanie zwrócone do poprawy, a jeśli takiego nie ma, pierwsze z kolejki. Zajmij je przez `start_task`.\n\
                 3. Wykonaj je i sprawdź wynik.\n\
                 4. Zakończ przez `finish_task`. Napisz podsumowanie dla agenta, który nie zobaczy zmian w kodzie: co teraz działa, gdzie to jest, jakie decyzje zapadły i na co uważać.\n\
                 5. Jeśli po drodze wyszła nowa praca, dodaj ją przez `add_tasks` zamiast rozszerzać zadanie."
            )
        }
        "digest" => "Zwiń ukończone zadania na tablicy Shive, żeby następny agent nie musiał ich czytać.\n\n\
             1. Wywołaj `brief`. Sekcja o zakończonych zadaniach pokazuje obszary bez aktualnego podsumowania.\n\
             2. Dla każdego takiego obszaru wywołaj `brief` z tym obszarem i połącz dotychczasowe podsumowanie z nowymi wynikami.\n\
             3. Zapisz całość przez `write_digest`, podając w `covers` numery ujętych zadań. Opisz stan obecny, nie historię: co istnieje, gdzie leży, jakie decyzje obowiązują i jakie są pułapki. Pierwsza linia to jedno zdanie o całym obszarze.\n\
             4. Jeśli zmienił się obraz całego projektu, popraw opis ogólny przez `write_digest` bez obszaru."
            .to_owned(),
        _ => return None,
    })
}
