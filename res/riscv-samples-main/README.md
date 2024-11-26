# Exemples de programmes pour RISCV RV32I

Ce dépôt contient des exemples de programmes assembleur et C destinés à être compilés vers une cible
RISCV RV32I. 

Ces exemples sont utilisés dans le cadre d'une SAÉ de BUT Informatique à l'IUT de Lille dans
laquelle les étudiants doivent développer un émulateur RISCV minimaliste.

# Dépendances

Pour compiler les exemples de ce dépot, en plus d'outils de développement standard comme `make`,
vous aurez besoin de la suite de compilation gcc pour RISCV

- sous linux (debian et ubuntu) : `apt-get install gcc-riscv64-unknown-elf`
- sous macos, avec brew : `brew install riscv64-elf-gcc`

# Programmes assembleurs

Ces programmes sont disponibles dans le répertoire `assembly` et se composent d'exemples sous la forme
d'un fichier assembleur d'extension `.S` indépendant les uns des autres.

Lancer la commande `make` dans le répertoire `assembly` assemble tous les fichiers `.S` présents
dans le répertoire dans un fichier `.bin` correspondant (un par fichier `.S`). Les paramètres de
l'édition de lien considèrent que:

- la première instruction du programme assemblée à l'adresse 0 du fichier (et prévue pour être
  chargée à l'adresse 0 dans la mémoire de la plateforme RISCV émulée)
- si une section `.data` est présente dans le fichier assembleur, son contenu sera présent
  immédiatement après la section `.text` (le code) dans le fichier binaire produit.

# Programmes C

Ces programmes sont disponibles dans le répertoire `C`, chaque exemple étant dans son propre
répertoire. Pour compiler un programme, il suffit de lancer la commande `make` dans le répertoire
correspondant.

Le répertoire `skel` contient un skelette minimaliste à partir duquel d'autres exemples peuvent être
créés. La plupart des exemples utilisent directement des fichiers depuis ce répertoire via des liens
symboliques.

- `Makefile` : il s'agit du makefile principal qui permet la compilation croisée du programme C vers
  l'architecture RISCV RV32I. Le makefile est fait de façon à fabriquer un fichier binaire du même
  nom que le répertoire qui le contient à partir de tous les fichiers `.c` présents dans le
  répertoire.
- `crt0.S` : le point d'entrée **réel** du programme, il contient diverses initialisation
  nécessaires au bon fonctionnement d'un programme C (mise à 0 des données globales non initialisées
  et paramétrage de la pile). Il fournit également une fonction `sh_call` permettant de faire un
  appel *semihosting* à l'émulateur s'il ce dernier le supporte
- `link.ld` : le fichier de paramétrage de l'édition de lien
- `main.c` : un exemple minimal de programme qui demande à l'émulateur d'afficher `Hello world` à
  l'aide d'un appel *semihosting*
  

Le répertoire `tools` contient une librairie de sortie minimale vers le terminal de l'émulateur à
l'aide d'appel *semihosting*. Pour l'utiliser, il suffit de faire un lien symbolique des fichiers `tools/io.h` et
`tools/io.c` dans le répertoire du programme concerné. Cette librairie contient les fonctions :

- `puts` qui affiche une chaîne de caractère
- `putchar` qui affiche un caractère
- `puthex` qui affiche un nombre en représentation hexadécimale


Enfin, un script `new_sample.sh` permet de créer un nouvel exemple et créant le répertoire
correspondant et en établissant les liens symboliques nécessaires vers `skel`.

Pour ces programmes, le plan mémoire est un peu différent:

- la section `.text` commence à l'adresse 0
- Les 256 premiers octets ne sont pas utilisés
- La première instruction du programme (label `_start` dans le fichier `crt0.S`) est à l'adresse
  0x100
- Les section `.rodata`, `.srodata` et `.data` sont placées immédiatement après la section `.text`
- la section `.bss` est placée juste après (non présente dans le fichier binaire compilée)
- une pile de 4K est placée après la section `.bss`. Elle est initialisée par le début du programme
  (dans `crt0.S`) avant d'appeler la fonction `main`

# Tests unitaires

Le répertoire `unit-tests` contient des programmes effectuant des tests pour chaque instruction du
jeu RV32I. Reportez vous au fichier [unit-tests/README.md](unit-tests/README.md) pour les consignes
d'utilisation.

Pour que ces tests puissent fonctionner correctement, votre émulateur doit implémenter 2 opérations
de *semihosting* pour indiquer si un test a fonctionné ou échoué.
