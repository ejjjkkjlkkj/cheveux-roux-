# Sabri

Sabri est un langage de programmation orienté objet en cours de construction, avec une priorité forte donnée à l'accessibilité clavier et aux lecteurs d'écran.

## État actuel — 0.2.0
- Interpréteur Rust sans dépendance Rust externe.
- Variables, entiers, textes, booléens et opérations arithmétiques.
- Classes, instances, constructeur `init`, attributs, appels de méthodes et `self`.
- Diagnostics textuels et codes de sortie non nuls pour les erreurs d'exécution.
- Exemples et CI GitHub Actions.

## Exemple
```sabri
class Personne {
    fn init(nom) { self.nom = nom; }
    fn saluer() { return "Bonjour " + self.nom; }
}
let personne = new Personne("Sabri");
print personne.saluer();
```

## Compiler et exécuter
Installer Rust stable, puis :
```sh
cargo build --release
cargo run -- examples/hello.sabri
cargo run -- examples/objects.sabri
```
Le langage n'a aucune dépendance Rust externe à l'exécution. La compilation requiert Rust ; aucun service cloud n'est requis.

## Accessibilité
Voir [le contrat d'accessibilité](docs/accessibility.md). L'interface actuelle est une CLI textuelle et clavier. La compatibilité réelle avec NVDA, JAWS, Narrator et Orca n'est pas encore certifiée.

## Limites honnêtes
Sabri n'est pas encore un langage complet ni un compilateur autonome distribué. Il manque notamment les conditions, boucles, fonctions de premier niveau, modules, héritage, interfaces, système de types statique, gestion d'erreurs structurée, débogueur, LSP, tests de conformité étendus et binaires publiés. Le statut CI doit être vérifié avant toute déclaration de build validé.
