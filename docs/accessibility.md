# Contrat d’accessibilité Sabri

L’accessibilité fait partie du contrat du langage, de ses outils et de ses diagnostics.

## Exigences

- Toutes les commandes CLI fonctionnent au clavier et dans un terminal accessible.
- Les erreurs sont du texte structuré, stables et localisables (fichier, ligne, colonne).
- Aucun résultat essentiel n'est transmis uniquement par couleur, icône ou animation.
- Les sorties évitent les mises en page ASCII complexes et restent lisibles avec NVDA, JAWS, Narrator et Orca.
- Les outils interactifs devront exposer rôles, noms, états, relations et changements de focus via les API natives de la plateforme.
- Le serveur de langage devra fournir symboles, diagnostics, complétion et navigation sous forme structurée, sans OCR.
- Les tests automatisés couvriront la stabilité des diagnostics et le fonctionnement sans souris.

## Validation

Une compatibilité annoncée exige des essais documentés avec versions, système, lecteur d’écran, étapes et résultats. Une compilation réussie ne prouve pas à elle seule l’accessibilité.
