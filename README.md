# 🦀 Cozy Terminal Toys

Un workspace Rust de petits projets TUI construits avec [`ratatui`](https://ratatui.rs/) (`0.29`) et [`crossterm`](https://github.com/crossterm-rs/crossterm) (`0.28`).

---

## 📦 Projets du workspace

| Projet | Statut | Description |
|---|---|---|
| [`tamagochi`](./tamagochi/README.md) | ✅ Terminé | Compagnon de bureau ASCII animé avec stats (`hunger`, `happiness`, `energy`), humeurs, erreurs métier et architecture TEA. |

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
