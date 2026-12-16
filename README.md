# 🦀 Cozy Terminal Toys

Un workspace Rust regroupant trois petits projets TUI construits avec [`ratatui`](https://ratatui.rs/) (`0.29`) et [`crossterm`](https://github.com/crossterm-rs/crossterm) (`0.28`).

---

## 📦 Projets du workspace

| Projet | Statut | Description |
|---|---|---|
| [`tamagochi`](./tamagochi/README.md) | ✅ Terminé | Compagnon de bureau ASCII animé avec stats (`hunger`, `happiness`, `energy`), humeurs, erreurs métier et architecture TEA. |
| `boids` | 🚧 À venir | Simulation de nuée (*flocking* : séparation, alignement, cohésion) rendue avec `Canvas` et `Marker::Braille`. |
| `lan-drop` | 🚧 À venir | Chat P2P et transfert de fichiers en réseau local (broadcast UDP + transfert TCP). |

---

## 🚀 Commandes utiles

Depuis la racine du workspace (`cozy-terminal-toys/`) :

```bash
# Lancer tamagochi (nom par défaut : "Mochi")
cargo run -p tamagochi

# Lancer tamagochi avec un nom personnalisé
cargo run -p tamagochi -- Pixel

# Lancer tous les tests du workspace
cargo test

# Vérifier avec Clippy
cargo clippy -- -D warnings
```
