# Historial de cambios

[English](CHANGELOG.md) · **Español**

Lo que trajo y arregló cada versión de PulseLCD, de la más nueva a la más antigua. Las versiones publicadas tienen sus archivos, sus
notas en inglés y español y su SHA256 en [Releases](https://github.com/Yesid-Robayo/PulseLCD/releases).

Cuando sale una versión nueva, se añade arriba con el mismo contenido que sus notas.

## 0.2.0

- **Servidor de Discord.** PulseLCD ya tiene un sitio en **[Yesid's Workshop](https://discord.gg/xAa9xr9P8h)**, el
  servidor de Discord de todas mis apps, para pedir ayuda, reportar fallos y enterarte de las versiones nuevas. El
  servidor está en inglés. Los fallos ahora se reportan allí, con el formulario de `#bug-reports`.
- **Reporta un problema desde la app.** **Ajustes → Acerca de** tiene dos carteles de Discord: **Únete al Discord** y
  **Reportar en Discord**, que abre el servidor y prepara `pulselcd-report.log`, una copia limpia del log, ya
  seleccionada en su carpeta para adjuntarla en el formulario.
- **Registro depurado:** más limpio y fácil de compartir en un reporte.
- **Solo abre enlaces.** La app abre la invitación en tu navegador y no envía nada a Discord.

## 0.1.2

- **Ya no sale el aviso del Inicio rápido de Windows.** Decía que el Inicio rápido dejaba la pantalla en negro al encender, pero
  desactivarlo no sirvió: la pantalla siguió quedándose negra. Si lo desactivaste por el aviso, puedes volver a activarlo.
- **La pantalla negra al encender se sigue probando.** Aún no se sabe la causa. El equipo de pruebas vuelve a usar el Inicio rápido
  activado para comparar, y en las preguntas frecuentes del README está lo que se sabe hasta ahora.

## 0.1.1

- **Encuadra tu imagen de fondo.** Con una imagen de fondo, el editor de temas añade **Horizontal**, **Vertical** y **Zoom** en **Fondo**,
  para elegir qué parte se ve. El resultado aparece mientras los mueves, y los temas que ya tienes siguen centrados.

## 0.1.0

Primera versión. Es gratis, está en beta y se ofrece tal cual, **sin garantía**. Es **solo para la Turing Smart Screen de 3,5"** (480×320,
primera revisión); otros tamaños y modelos no funcionan.

### La pantalla

- **Espejo en vivo** del panel en la ventana.
- **Métricas:** CPU, GPU, FPS con Frame Generation, RAM, disco, red, latencia, tiempo encendido, reloj y clima sin cuenta.
- **Alertas** con un marco de color e iconos por temperatura y baterías de periféricos.
- **Elige lo que no es un juego** de la lista de programas abiertos, por el nombre de su ventana.
- **Limpieza de pantalla,** a mano o programada.

### Temas

- **Editor visual:** arrastrar, redimensionar, guías de alineación, deshacer, fuentes e imágenes propias, con una vista previa dibujada
  por el mismo código que el panel.
- **21 temas originales:** espacio, pixel art, ciudades de neón, mazmorras, naturaleza y más, con fondos generados por código.
- **Tu biblioteca, a tu manera:** edita cualquier tema incluido directamente, vuelve al original, quita los que no quieras, de uno en uno o varios a la
  vez, y elige cuáles restaurar sin tocar los demás.

### Un panel que se cuida solo

- **Resincroniza sin reiniciar** al empezar cada sesión.
- **Se repinta solo** tras conectar y cada 30 minutos.
- **Mide cuánto tarda cada cuadro** para detectar un panel atascado y arreglarlo.
- **Vuelve a conectar solo** si el panel se cae, y te avisa de que revises el cable si no vuelve.
- **Cierre limpio:** termina la imagen en curso antes de que el PC se suspenda o se apague.
- **Avisa del Inicio rápido de Windows** si está activo, porque se relaciona con la pantalla en negro al encender, y muestra cómo quitarlo.

### Ligero y seguro

- **Funciona sin permisos de administrador.** Solo los tiene un ayudante aparte de 350 KB, para la temperatura del CPU y los FPS.
- **Sin telemetría y sin cuentas.**
- **Aviso de versiones nuevas,** apagado de salida: solo pregunta a GitHub el número de versión, y no descarga nada.
