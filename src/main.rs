use std::collections::HashMap;

// ============================================================
// Exercice 1 — Moyenne, médiane et mode d'un Vec<i32>
// ============================================================
//
// &[i32] — C'est quoi ce type ?
// ─────────────────────────────
// &  = "référence" = on EMPRUNTE les données, on ne les prend pas
// [i32] = "slice" = une vue sur une suite de i32 en mémoire
//
// Pourquoi &[i32] au lieu de Vec<i32> ?
// - Si on écrit fn stats(numbers: Vec<i32>), la fonction PREND le vecteur
//   (ownership/move). Après l'appel, on ne pourrait plus utiliser `notes` !
// - Avec &[i32], on EMPRUNTE juste une vue en lecture. Le vecteur reste
//   à son propriétaire (main). C'est comme prêter un livre : tu le lis
//   mais tu ne le gardes pas.
// - En plus, &[i32] accepte à la fois des Vec et des tableaux fixes,
//   c'est plus flexible.
//
// Le retour (f64, f64, i32) est un TUPLE : on retourne 3 valeurs d'un coup.

fn stats(numbers: &[i32]) -> (f64, f64, i32) {
    // --- Moyenne ---
    let sum: i32 = numbers.iter().sum();
    let moyenne: f64 = sum as f64 / numbers.len() as f64;

    // --- Médiane (valeur du milieu une fois trié) ---
    // numbers.to_vec() crée une COPIE du vecteur
    // Pourquoi copier ? Parce que numbers est un emprunt (&), on ne peut pas
    // le modifier. Or sort() modifie le vecteur en place → il faut une copie.
    let mut sorted = numbers.to_vec();
    sorted.sort();
    // Si le nombre d'éléments est pair, la médiane est la moyenne des 2 du milieu
    // Si impair, c'est juste l'élément du milieu
    let mediane = if sorted.len() % 2 == 0 {
        let mid = sorted.len() / 2;
        (sorted[mid - 1] + sorted[mid]) as f64 / 2.0
    } else {
        sorted[sorted.len() / 2] as f64
    };

    // --- Mode (valeur la plus fréquente) ---

    // HashMap<i32, i32> = dictionnaire { valeur → nombre d'apparitions }
    let mut counts = HashMap::new();
    for &n in numbers {
        // Analogie : si &x est l'adresse d'une maison, *(&x) c'est la maison.
        *counts.entry(n).or_insert(0) += 1;
    }

    // counts.iter() → itère sur des paires (&clé, &compteur)
    // .max_by_key(|&(_, count)| count) → trouve la paire avec le plus grand compteur
    //   |&(_, count)| → closure qui destructure la paire :
    //     & déballe la référence
    //     _ ignore la clé (on s'en fiche pour comparer)
    //     count prend le compteur
    // .unwrap() → on sait que le vecteur n'est pas vide, donc il y a un max
    // .0 → prend le premier élément du tuple (la clé = la valeur la plus fréquente)
    // * → déréférence car .0 donne une &i32, on veut un i32
    let mode = *counts.iter().max_by_key(|&(_, count)| count).unwrap().0;

    (moyenne, mediane, mode)
}

// ============================================================
// Exercice 2 — Pig Latin
// ============================================================
//
// &str — C'est quoi ?
// ────────────────────
// &str est une référence vers une chaîne de caractères.
// C'est comme &[i32] mais pour du texte.
// - "hello" est de type &str (chaîne stockée dans le binaire)
// - &String se convertit automatiquement en &str
//
// String vs &str :
// - String = chaîne que tu POSSÈDES, modifiable, sur le heap
// - &str   = chaîne que tu EMPRUNTES, lecture seule
//
// La fonction retourne un String car on CRÉE une nouvelle chaîne.

fn pig_latin(word: &str) -> String {
    let vowels = ['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U'];

    // .chars() → itère sur les caractères Unicode du mot
    // .next()  → prend le premier caractère (retourne Option<char>)
    // .unwrap() → extrait le char du Some (on suppose que le mot n'est pas vide)
    let first = word.chars().next().unwrap();

    // .contains(&first) → vérifie si first est dans le tableau
    //            ^
    //            & car contains attend une référence (on emprunte first)
    if vowels.contains(&first) {
        format!("{word}-hay")
    } else {
        // .skip(1) → saute le premier caractère
        // .collect() → rassemble les caractères restants en un String
        let rest: String = word.chars().skip(1).collect();
        format!("{rest}-{first}ay")
    }
}

// ============================================================
// Exercice 3 — Annuaire téléphonique
// ============================================================
//
// HashMap<String, Vec<String>>
// ────────────────────────────
// C'est un dictionnaire où :
// - la clé est un String (le nom du contact)
// - la valeur est un Vec<String> (la LISTE de ses numéros)
//
// Un contact peut avoir plusieurs numéros, d'où le Vec.

fn annuaire_demo() {
    let mut annuaire: HashMap<String, Vec<String>> = HashMap::new();

    // entry("Alice") → cherche "Alice" dans la HashMap
    // .or_insert_with(Vec::new) → si "Alice" n'existe pas, crée un Vec vide
    //   or_insert_with prend une CLOSURE (|| Vec::new) au lieu d'une valeur
    //   directe. Ça évite de créer un Vec inutilement si la clé existe déjà.
    // .push(...) → ajoute le numéro dans le Vec d'Alice
    annuaire
        .entry("Alice".to_string())
        .or_insert_with(Vec::new)
        .push("06 12 34 56 78".to_string());

    // Alice existe déjà → or_insert_with ne crée PAS un nouveau Vec,
    // il retourne le Vec existant, et on push dedans
    annuaire
        .entry("Alice".to_string())
        .or_insert_with(Vec::new)
        .push("01 23 45 67 89".to_string());

    annuaire
        .entry("Bob".to_string())
        .or_insert_with(Vec::new)
        .push("07 98 76 54 32".to_string());

    // &annuaire → on EMPRUNTE la HashMap pour itérer sans la consommer
    // (nom, numeros) → destructuring : chaque entrée est une paire (clé, valeur)
    for (nom, numeros) in &annuaire {
        println!("{nom} :");
        for num in numeros {
            println!("  - {num}");
        }
    }

    // .get("Alice") retourne Option<&Vec<String>>
    //   Some(&vec) si Alice existe
    //   None si Alice n'existe pas
    match annuaire.get("Alice") {
        Some(nums) => println!("\nAlice a {} numéro(s)", nums.len()),
        None => println!("\nAlice non trouvée"),
    }
}

fn main() {
    // --- Exercice 1 ---
    println!("--- Stats ---");
    let notes = vec![3, 15, 20, 9, 12, 11, 9];

    // &notes → on passe une RÉFÉRENCE au vecteur (on le prête)
    // La fonction reçoit un &[i32] (slice), et &Vec<i32> se convertit
    // automatiquement en &[i32] (c'est le "deref coercion" de Rust)
    let (moyenne, mediane, mode) = stats(&notes);

    // notes est toujours utilisable ici car on l'a juste emprunté !
    println!("Notes : {notes:?}");
    // {moyenne:.2} → affiche avec 2 décimales
    println!("Moyenne : {moyenne:.2}");
    println!("Médiane : {mediane}");
    println!("Mode : {mode}");

    // --- Exercice 2 ---
    println!("\n--- Pig Latin ---");
    let words = ["first", "apple", "hello", "ear"];
    for word in words {
        println!("{word} → {}", pig_latin(word));
    }

    // --- Exercice 3 ---
    println!("\n--- Annuaire ---");
    annuaire_demo();
}
