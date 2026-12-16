# 🐾 Tamagochi

Un compagnon de bureau animé en ASCII dans le terminal, écrit en Rust avec [`ratatui`](https://ratatui.rs/) et [`crossterm`](https://github.com/crossterm-rs/crossterm), structuré selon **The Elm Architecture (TEA / MVU)**.

---

## ✨ Fonctionnalités

- **Simulation autonome** (tick toutes les `250 ms`) :
  - Animation ASCII à 2 frames adaptée à l'humeur du compagnon.
  - Évolution probabiliste des statistiques (`25 %` par tick) avec mise à jour garantie au bout de `8` ticks.
- **3 statistiques (`0..=100`)** : `Hunger`, `Happiness` et `Energy`, affichées avec des jauges colorées selon les seuils.
- **5 humeurs (`Mood`)** évaluées par priorité : `Sleeping` → `Hungry` → `Tired` → `Sad` → `Happy`.
- **Gestion d'erreurs dédiée (`PetError` / `ErrorLog`)** : avertit dans l'interface si une action est refusée (compagnon endormi, trop fatigué, déjà rassasié ou déjà au maximum de bonheur).

---

## ⌨️ Commandes

| Touche | Action |
|---|---|
| `f` / `F` | Nourrir (`+30` satiété, impossible si endormi ou déjà à `100`) |
| `p` / `P` | Jouer (`+27` bonheur, `-15` énergie, impossible si endormi, fatigué ou déjà à `100`) |
| `s` / `S` | Endormir / réveiller (régénère l'énergie en dormant) |
| `q` / `Q` / `Esc` | Quitter proprement |

---

## 🚀 Lancer le projet

Depuis la racine du workspace (`cozy-terminal-toys/`) ou depuis `tamagochi/` :

```bash
# Lancer avec le nom par défaut ("Mochi")
cargo run -p tamagochi

# Lancer avec un nom personnalisé
cargo run -p tamagochi -- Pixel
```

### Tests & vérifications

```bash
cargo test -p tamagochi
cargo clippy -p tamagochi -- -D warnings
```

---

## 🏗️ Architecture (TEA / MVU)

```text
Clavier / Timer (main.rs)  ──▶  Action  ──▶  App::update() (app.rs)  ──▶  Pet & ErrorLog
                                                      │
                                                      ▼ (&App en lecture seule)
                                               ui::render() (ui.rs)
```

- **`src/pet.rs`** : modèle métier (`Pet`, `Mood`, `step`, `update`, `feed`, `play`, `toggle_sleep`, helpers booléens et tests unitaires).
- **`src/pet_error.rs`** : erreurs métier (`PetError` + `Display`/`Error`) et journal `ErrorLog` (+ tests unitaires).
- **`src/app.rs`** : état global `App`, `enum Action` et `App::update` (+ tests unitaires).
- **`src/ui.rs`** : vue `ratatui` pure en lecture seule (`Header`, sprite ASCII animé, 3 `Gauge`, bandeau d'erreur, `Footer`).
- **`src/main.rs`** : initialisation/restauration du terminal et boucle d'événements `crossterm`.
