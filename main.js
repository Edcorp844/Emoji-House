import { default as init, Game } from "./pkg/emojihouse.js";

let gameInstance;

window.onload = async function () {
    const root = document.getElementById("wasm-root");
    await init();

    const width = window.innerWidth;
    const height = window.innerHeight;

    gameInstance = new Game(1, "#wasm-root", width, height);
    gameInstance.set_up();

    window.addEventListener("keydown", (event) => {
        if (gameInstance) gameInstance.handle_keydown(event.key);
    });

    window.addEventListener("keyup", (event) => {
        if (gameInstance) gameInstance.handle_keyup(event.key);
    });

    window.addEventListener("mousemove", (event) => {
        if (document.pointerLockElement && gameInstance) {
            gameInstance.handle_mouse_move(1, event.movementX);
        }
    });

    root.addEventListener("mousedown", () => {
        if (gameInstance) gameInstance.handle_mousedown();
    });

    root.addEventListener("click", () => {
        root.requestPointerLock();
    });
    function loop() {
        if (gameInstance) {
            gameInstance.update(1);
        }
        requestAnimationFrame(loop);
    }
    requestAnimationFrame(loop);
}