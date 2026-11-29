# Apuntes

Aplicación de escritorio para la creación y organización de notas, desarrollada íntegramente en Rust y orientada al trabajo local.

## 1. Propósito

Apuntes es una aplicación de notas local-first cuyo objetivo es ofrecer un espacio de trabajo personal para crear, organizar y consultar información.

Su concepto toma como referencia aplicaciones como Notion y AFFiNE, sin pretender reproducir su arquitectura ni depender de ellas. AFFiNE se utiliza exclusivamente como referencia de lectura.

La aplicación tendrá una interfaz gráfica desarrollada en Rust y almacenará los datos localmente, sin depender de servicios en la nube para su funcionamiento básico.

## 2. Alcance del MVP

La primera versión (v0.1) estará orientada a establecer los fundamentos de una aplicación de notas funcional:

- Organización de información mediante páginas.
- Persistencia local de los datos.
- Interfaz gráfica de escritorio.
- Separación entre la lógica de la aplicación y su presentación visual.

El conjunto exacto de funcionalidades de esta primera versión todavía está por definir. Entre las decisiones pendientes se encuentran los tipos de bloques de contenido, la búsqueda local y el sistema de deshacer y rehacer.

### Modelo de páginas

- **Establecido:** se adopta el **modelo directo**, donde las páginas pueden contener subpáginas mediante una referencia opcional a una página padre (`parent_id`), sin carpetas independientes.
- **Establecido:** los metadatos y la ubicación jerárquica de cada página se tratan de forma independiente respecto a su contenido interno.
- **Por definir:** formato de almacenamiento del contenido de cada página, reglas de orden entre páginas hermanas, prevención de ciclos al mover páginas y comportamiento de papelera y restauración frente al borrado directo.

### Fuera del alcance inicial

No forman parte del MVP:

- Sincronización en la nube.
- Colaboración en tiempo real.
- Plugins de terceros.
- Canvas infinito.

Estas funcionalidades podrán reconsiderarse en etapas posteriores, pero no condicionarán la arquitectura inicial.

## 3. Stack tecnológico

| Componente | Tecnología |
|---|---|
| Lenguaje | Rust |
| Interfaz gráfica | Iced |
| Persistencia | SQLite |
| Integración SQLite | rusqlite |
| Compilación de SQLite | Característica `bundled` |

Se utilizará el canal estable de Rust mediante rustup.

Las versiones concretas de las dependencias se establecerán en los manifiestos de Cargo cuando se inicialice el proyecto.

## 4. Principios arquitectónicos

La aplicación deberá mantener separadas las responsabilidades de:

- **Dominio:** reglas y comportamiento de la aplicación.
- **Persistencia:** almacenamiento, recuperación y gestión de los datos mediante SQLite.
- **Interfaz:** presentación visual e interacción con el usuario mediante Iced.

El núcleo de la aplicación deberá poder probarse sin depender de una interfaz gráfica ni de un servidor de ventanas.

La separación podrá implementarse inicialmente mediante módulos o mediante varios crates. La elección de la estructura concreta queda pendiente de evaluación durante la inicialización del proyecto.

## 5. Compatibilidad gráfica

La aplicación estará orientada a Linux x86_64.

Los criterios establecidos son:

- Soporte de compilación para X11 y Wayland.
- No imponer un backend gráfico específico.
- Aprovechar la aceleración gráfica por hardware cuando esté disponible.
- Contemplar renderizado por software para equipos sin aceleración compatible.
- No exigir una GPU dedicada.
- No utilizar MUSL como estrategia para obtener un ejecutable gráfico universal.

La compatibilidad real de los renderizadores y de ambos entornos gráficos deberá comprobarse mediante pruebas de ejecución.

## 6. Distribución

El objetivo de distribución es ofrecer un único archivo descargable en formato AppImage para Linux x86_64.

La base inicial de compilación será Ubuntu 22.04 LTS, con glibc 2.35.

Se utilizará esta versión como referencia para buscar compatibilidad con distribuciones que dispongan de una versión de glibc igual o posterior. Esto constituye un objetivo de compatibilidad, no una garantía universal de ejecución.

El AppImage podrá incorporar las bibliotecas de usuario que correspondan, pero deberá respetar las dependencias propias del sistema anfitrión, especialmente glibc, el entorno gráfico y los controladores gráficos.

El procedimiento definitivo de empaquetado y las pruebas en distintas distribuciones quedan pendientes.

## 7. Entorno de desarrollo

El desarrollo y la futura compilación de distribución utilizarán como base común Ubuntu 22.04 LTS mediante Docker y DevContainer.

El entorno inicial incluye:

- Toolchain Rust estable.
- Cargo, Clippy y Rustfmt.
- Dependencias de compilación para X11 y Wayland.
- Bibliotecas necesarias para el desarrollo gráfico.
- Herramientas de compilación C para SQLite bundled.

El contenedor deberá poder construirse y arrancar sin exigir acceso a una GPU ni a los sockets gráficos del anfitrión.

El acceso gráfico y a dispositivos como `/dev/dri` se habilitará de forma específica cuando sea necesario ejecutar y probar la interfaz gráfica.

## 8. Estado de las decisiones

Las decisiones de este documento representan el punto de partida del proyecto. No todas las características y mecanismos de implementación están definidos.

Se distinguirán tres estados:

- **Establecido:** decisión adoptada para el proyecto.
- **Por definir:** decisión de diseño o alcance que todavía requiere evaluación.
- **Por validar:** decisión o requisito que necesita una prueba técnica para comprobar su viabilidad.

El README podrá evolucionar a medida que el proyecto avance, siempre que los cambios respondan a necesidades reales y no introduzcan complejidad innecesaria.

---

**Objetivo principal:** construir progresivamente una aplicación de notas local-first en Rust, comprendiendo y validando cada componente de su arquitectura antes de ampliar su alcance.
