# Spécification initiale de Sabri 0.1

## Syntaxe

- Commentaires sur une ligne : `// texte`.
- Déclaration : `let nom = expression;`.
- Affichage : `print expression;`.
- Classes : `class Nom { fn methode(parametre) { ... } }`.
- Retour : `return expression;`.
- Types de valeurs initiaux : entier signé 64 bits, texte, booléen et vide.
- Opérateurs arithmétiques : `+`, `-`, `*`, `/`. L’addition concatène aussi deux textes.

## Exécution

La version 0.1 est un interpréteur expérimental. Les déclarations de classe sont reconnues, mais l’instanciation et les appels de méthodes ne sont pas encore implémentés. La syntaxe et les capacités restent susceptibles d’évoluer.

## Exemple

```sabri
let nom = "Sabri";
print "Bonjour " + nom;
print 6 * 7;
```
