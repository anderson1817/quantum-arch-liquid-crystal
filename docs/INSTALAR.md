# Instalar Quantum Glass

Tres pasos. No necesitas saber de Linux ni poner tu contraseña.

[Read it in English](../README.md#install-in-3-steps)

<img src="../screenshots/desktop.png" alt="Así queda tu escritorio" width="100%">

## Paso 1: mira tu versión

Abre **Kitty** (la terminal) desde el menú de inicio. Pega esto con `Ctrl + Shift + V` y pulsa `Enter`:

```bash
pacman -Q quantum-shell
```

| Si dice | Qué hacer |
|---|---|
| `quantum-shell 1.0.0-117` | Perfecto, ve al paso 2 |
| Un número menor | Actualiza Quantum desde **Centro Quantum › Actualiza**, reinicia y vuelve a mirar |
| Un número mayor | Espera: todavía no hay una versión probada para la tuya |

Si te equivocas no pasa nada: con otra versión el instalador se detiene sin cambiar nada.

## Paso 2: instala

Pega todo esto y pulsa `Enter`:

```bash
cd ~ && curl -fL -o quantum-glass.tar.gz https://github.com/anderson1817/quantum-arch-liquid-crystal/releases/download/v6.0-rc3/quantum-glass.tar.gz && tar -xzf quantum-glass.tar.gz && bash quantum-glass/quantum-glass aplicar
```

## Paso 3: espera un minuto

La pantalla parpadea un par de veces. **Es normal, no cierres la terminal.** Termina cuando leas:

```
✓ Quantum Glass 6.0-rc3 by Root está listo.
```

## Ahora hazlo tuyo

- **Widgets:** clic derecho en el escritorio › **Editar widgets**. Arrastra para mover y estira desde los bordes.
- **Vidrio y colores:** `Super + P` abre Personalizar.
- **Visualizador de música:** necesita un paquete más (este sí pide tu contraseña): `sudo pacman -S cava`
- **¿PC lento?** Personalizar › Rendimiento › **Patata**.

## Si quieres quitarlo

```bash
~/.local/bin/quantum-glass restaurar
```

Vuelve la shell que tenías antes.

## Si la pantalla queda negra

1. Pulsa `Ctrl + Alt + F3` y entra con tu usuario y contraseña.
2. Escribe `~/.local/bin/quantum-glass rescate` y pulsa `Enter`.
3. Escribe `reboot`.

Se abre la shell oficial de Quantum. Después cuéntalo en [Issues](https://github.com/anderson1817/quantum-arch-liquid-crystal/issues) con el modelo de tu PC y una captura.
