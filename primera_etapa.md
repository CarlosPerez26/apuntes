# Alcance inicial mínimo funcional — Apuntes v0.1

## 1. Propósito

Desarrollar una aplicación de escritorio de notas local-first, íntegramente en Rust, que permita crear, organizar, editar y consultar información mediante páginas con contenido estructurado.

La aplicación funcionará localmente, sin depender de servicios en la nube ni de una conexión a Internet para sus operaciones principales.

## 2. Funcionalidades incluidas

### 2.1. Gestión de páginas
- Crear páginas.
- Asignar y modificar títulos.
- Consultar y abrir páginas.
- Organizar páginas mediante una jerarquía de páginas principales y subpáginas.
- Mover páginas entre diferentes niveles jerárquicos.
- Mantener un orden definido entre páginas hermanas.
- Evitar ciclos en la jerarquía.
- Enviar páginas a una papelera y permitir su restauración, conservando la jerarquía de sus subpáginas.

### 2.2. Contenido estructurado
- Permitir que cada página contenga bloques de contenido independientes.
- Incorporar inicialmente bloques de texto y encabezados.
- Mantener el orden de los bloques dentro de cada página.
- Permitir crear, editar y eliminar bloques.
- Mantener separado el contenido de una página de sus metadatos y ubicación jerárquica.

El formato definitivo de almacenamiento del contenido y las posibilidades de anidamiento de bloques quedan pendientes de definición.

### 2.3. Interfaz gráfica
- Proporcionar una interfaz de escritorio.
- Mostrar un árbol de navegación con las páginas y subpáginas.
- Permitir seleccionar y abrir páginas.
- Presentar y editar el contenido de la página seleccionada.
- Ofrecer controles básicos para crear, organizar y gestionar páginas y bloques.

### 2.4. Persistencia local
- Utilizar SQLite como almacenamiento persistente.
- Integrar SQLite mediante `rusqlite` con compilación de SQLite incluida.
- Conservar páginas, jerarquías y contenidos después de cerrar y volver a abrir la aplicación.
- Separar las responsabilidades de dominio, persistencia y presentación.

## 3. Tecnologías establecidas

- Lenguaje: Rust.
- Interfaz gráfica: Iced.
- Base de datos: SQLite.
- Integración SQLite: rusqlite con SQLite bundled.
- Entorno de desarrollo: Docker / DevContainer basado en Ubuntu 22.04.
- Plataforma inicial: Linux x86_64.

## 4. Fuera del alcance de v0.1

- Sincronización en la nube entre dispositivos.
- Colaboración en tiempo real.
- Múltiples usuarios y gestión de permisos.
- Vistas de bases de datos como tablas, tableros o calendarios.
- Funcionalidades de inteligencia artificial.
- Búsqueda semántica y embeddings.
- Plugins y extensiones.
- Lienzo infinito.
- Aplicaciones móviles.
- Borrado definitivo y gestión avanzada de recuperación de datos.

## 5. Criterios generales de aceptación

La versión inicial se considerará funcional cuando permita:

1. Crear y organizar páginas y subpáginas.
2. Cambiar su ubicación y orden sin producir ciclos.
3. Enviar páginas a la papelera y restaurarlas.
4. Crear, modificar y eliminar bloques de contenido.
5. Cerrar y volver a abrir la aplicación conservando la información.
6. Navegar entre páginas mediante la interfaz gráfica.
7. Ejecutar las operaciones principales sin conexión a Internet.

## 6. Decisiones pendientes

- Formato definitivo de almacenamiento del contenido de los bloques.
- Tipos adicionales de bloques y reglas de anidamiento.
- Algoritmo concreto para mantener el orden de páginas y bloques.
- Comportamiento detallado de la papelera y restauración.
- Estructura modular definitiva del proyecto.
- Versiones exactas de las dependencias de Rust.

Estas decisiones se resolverán durante el diseño y desarrollo, sin ampliar innecesariamente el alcance inicial.
