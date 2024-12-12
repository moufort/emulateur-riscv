# MEMORY 

- passer en Vec<u8> pour être dynamique
- repérer les methodes a ajouter dans la méthodes, comme ajouter un tableau a une certaines adresses

# CPU

- ajouter des sécurité et des vérifications pour éviter les bugs non prévus

# RIVEMUL

- Copier semihosting en retirant les opérations de semihostings quand le semihostings sera terminé

# DISAS

- vérifier qu'il rend bien le même truc que le prof

# test

- essayer de faire tourné les test type crc pour s'assurer du bon fonctionnement du programme

# emul

- ajouter les opérations de débug restant
- ajouter les options pour la commandes manquantes
- changer decode_memoire pour qu'ils ressemblent plus a emu_loop
- changer les rendu de string pour qu'ils renvoie un string au lieu de prinln direct