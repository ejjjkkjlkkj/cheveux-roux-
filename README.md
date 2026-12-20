# Sabri

Sabri est un langage de programmation en construction, orienté objet et pensé pour être utilisable par tous, avec une accessibilité native pour les personnes aveugles et malvoyantes.

## Autonomie du projet

Le compilateur/interpréteur est écrit en Rust. Le projet ne dépend d'aucune bibliothèque Rust externe à l'exécution ni d'aucun service cloud. Rust/Cargo sont requis pour construire le binaire. L'objectif à terme est une chaîne d'outils autonome, distribuable hors ligne.

## État réel — version 0.1

- [x] Dépôt Cargo sans dépendance externe.
- [x] Lexer et analyseur syntaxique initiaux.
- [x] Variables, entiers, textes, booléens, calculs et affichage.
- [x] Première syntaxe de déclaration de classe.
- [x] Exemple exécutable et pipeline GitHub Actions.
- [ ] Système objet complet : instances, champs, méthodes et polymorphisme.
- [ ] Système de types statique et diagnostics fichier/ligne/colonne.
- [ ] Bibliothèque standard, modules, gestion des erreurs et tests unitaires.
- [ ] Serveur LSP et intégration IDE accessible.
- [ ] Validation réelle NVDA, JAWS, Narrator et Orca.

**Important :** cette version est un prototype interprété. La syntaxe de classe est reconnue, mais les méthodes et instances ne sont pas encore opérationnelles. Ne pas présenter ces fonctions comme livrées.

## Exemple

```sabri
let nom = "Sabri";
print "Bonjour " + nom;
print 6 * 7;
```

Exécuter :

```sh
cargo run -- examples/hello.sabri
```

## Accessibilité

L'interface en ligne de commande est conçue pour être pilotable au clavier et produire du texte linéaire. Le contrat d'accessibilité complet est décrit dans [docs/accessibility.md](docs/accessibility.md). Une compatibilité lecteur d'écran ne sera annoncée qu'après validation sur les environnements concernés.

## Documentation

- [Spécification du langage](docs/language-spec.md)
- [Contrat d'accessibilité](docs/accessibility.md)
