# Spécification du langage Sabri 0.2

Sabri est un langage interprété, autonome à l'exécution et conçu pour des interfaces textuelles accessibles. Cette spécification décrit les constructions présentes dans le moteur.

## Syntaxe
- Commentaires sur une ligne : `// commentaire`.
- Déclaration : `let nom = expression;`.
- Affectation : `nom = expression;`.
- Affichage : `print expression;`.
- Classe : `class Nom { fn methode(parametres) { ... } }`.
- Instance : `let objet = new Nom(arguments);`.
- Accès/affectation d'attribut : `objet.nom` et `objet.nom = valeur;`.
- Appel de méthode : `objet.methode(arguments)`.
- Retour : `return expression;`.
- Booléens : `true`, `false`.
- Types : entier signé 64 bits, texte UTF-8, booléen, objet et valeur vide.
- Opérateurs : `+`, `-`, `*`, `/`; `+` concatène deux textes.
- Échappements : `\n`, `\r`, `\t`, `\"` et `\\`.

## Modèle objet
Chaque classe définit des méthodes avec `fn`. La méthode spéciale `init` est appelée automatiquement par `new Nom(...)`. Dans une méthode, `self` désigne l'instance courante. Les attributs sont créés lors de leur première affectation. L'héritage, les interfaces, les propriétés typées et la visibilité public/privé ne sont pas implémentés.

## Diagnostics et limites
Les erreurs sont écrites sur stderr en texte lisible, avec un code de sortie non nul. Les numéros de ligne/colonne, pile d'appels, types statiques, modules, fonctions de premier niveau, collections, boucles, conditions, exceptions et débogueur restent à développer. Les entiers utilisent des opérations contrôlées afin de signaler les débordements.

## Exemple
```sabri
class Personne {
    fn init(nom) { self.nom = nom; }
    fn saluer() { return "Bonjour " + self.nom; }
}
let personne = new Personne("Sabri");
print personne.saluer();
```

## Autonomie
Le moteur n'utilise aucune dépendance Rust externe. La compilation nécessite une toolchain Rust ; le binaire compilé peut ensuite exécuter les fichiers Sabri sans réseau ni service cloud.
