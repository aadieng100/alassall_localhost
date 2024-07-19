const incrementBtn = document.getElementById('incrementBtn');
const decrementBtn = document.getElementById('decrementBtn');
const counterDisplay = document.getElementById('counter');

// Variable pour stocker le nombre
let n = 0;

// Fonction pour mettre à jour l'affichage du compteur
function updateCounter() {
    counterDisplay.textContent = n;
    counterDisplay.style.color = n % 2 == 0 ? "red" : "blue";
}

// Gestion des événements de clic
incrementBtn.addEventListener('click', function() {
    n++;
    updateCounter();
});

decrementBtn.addEventListener('click', function() {
    n--;
    updateCounter();
});