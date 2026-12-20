# Contrat d'accessibilité Sabri

## Principes obligatoires
1. **CLI d'abord** : toutes les commandes sont utilisables au clavier, sans souris obligatoire.
2. **Sortie textuelle** : résultats et diagnostics sont du texte standard/stderr, sans interface graphique imposée.
3. **Pas de dépendance OCR** : l'accès au langage ne repose pas sur la reconnaissance d'image.
4. **Messages explicites** : les erreurs doivent nommer la cause et le symbole concerné dès que possible.
5. **Comportement déterministe** : même entrée et même version doivent produire le même résultat.
6. **Aucune télémétrie** : le moteur local ne transmet aucun contenu.
7. **Pas de dépendance cloud** : édition, compilation et exécution de base doivent fonctionner localement.

## Ergonomie cible
- Messages d'erreur avec fichier, ligne, colonne, extrait et suggestion.
- Options CLI stables : aide, version, vérification syntaxique, exécution et sortie machine.
- Documentation compatible lecteurs d'écran, titres structurés et exemples copiables.
- Diagnostics accessibles aux outils d'édition et lecteurs d'écran.
- LSP avec navigation clavier, symboles, diagnostics et complétion sémantique.
- Tests automatisés de stdout/stderr et des codes de sortie.
- Aucun statut communiqué uniquement par couleur, animation ou son.

## Validation
Ce contrat est une cible d'ingénierie, pas une preuve de compatibilité NVDA/JAWS. Toute validation avec NVDA, JAWS, Narrator et Orca doit documenter versions, environnement, scénario et résultat PASS/FAIL. Une exécution en CI ne constitue pas une validation physique de lecteur d'écran.
