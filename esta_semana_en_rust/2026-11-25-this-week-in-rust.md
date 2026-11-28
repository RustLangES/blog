---
title: "Esta semana en Rust #135"
number_of_week: 135
description: El crate de esta semana es i_overlay, que proporciona un conjunto de operaciones geométricas sobre polígonos y cadenas de segmentos de línea que funcionan completamente con matemáticas enteras. 
date: 2026-11-25
tags:
  - rust
  - comunidad
  - "esta semana en rust"
---


¡Hola y bienvenidos a otro número de *This Week in Rust*! 
[Rust](https://www.rust-lang.org/) es un lenguaje de programación que empodera a todo el mundo para crear software fiable y eficiente. 
Este es un resumen semanal de su progreso y de su comunidad. 
¿Quieres que se mencione algo? Etiquetácanos en
[@thisweekinrust.bsky.social](https://bsky.app/profile/thisweekinrust.bsky.social) en Bluesky o
[@ThisWeekinRust](https://mastodon.social/@thisweekinrust) en mastodon.social, o
[envíanos una pull request](https://github.com/rust-lang/this-week-in-rust). 
¿Quieres involucrarte? [Nos encantan las contribuciones](https://github.com/rust-lang/rust/blob/main/CONTRIBUTING.md). 

*This Week in Rust* se desarrolla abiertamente [en GitHub](https://github.com/rust-lang/this-week-in-rust) y los archivos pueden consultarse en [this-week-in-rust.org](https://this-week-in-rust.org/). 
Si encuentra algún error en el número de esta semana, [por favor envíe un PR](https://github.com/rust-lang/this-week-in-rust/pulls). 

¿Quieres TWIR en tu bandeja de entrada? [Suscríbete aquí](https://this-week-in-rust.us11.list-manage.com/subscribe?u=fd84c1c757e02889a9b08d289&id=0ed8b72485). 

## Actualizaciones de la comunidad Rust

<!-- Estimados colaboradores de la comunidad: Por favor, lean README.md para obtener orientación sobre las aportaciones. Cada enlace enviado debe tener la forma: * [Título de la página vinculada](https://example.com/my_article) Si añades un enlace a un contenido no textual, por favor prefijalo con '[vídeo]' o '[audio]': * [vídeo] [Título del vídeo enlazado](https://example.com/my_video_article) * [audio] [Título del archivo de audio vinculado](https://example.com/my_podcast) Si no sabes qué categoría usar, siéntete libre de enviar una PR de todos modos y simplemente pide a los editores que seleccionen la categoría. -->

### Oficial

* [anunciando Rust 1.100.0](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/)
* [Rust All Hands 2027](https://blog.rust-lang.org/inside-rust/2026/11/23/all-hands-2027/)

### Fundación

* [agujas, pajares y números entre 0 y 1](https://rustfoundation.org/media/needles-haystacks-and-numbers-between-0-and-1/)

### Boletines

* [Scientific Computing in Rust #24 (noviembre 2026)](https://scientificcomputing.rs/monthly/2026-11)
* [El Rustaceo Incrustado Número #85](https://www.theembeddedrustacean.com/p/the-embedded-rustacean-issue-85)

### Actualizaciones de proyectos/herramientas

<!-- NOTA IMPORTANTE: Ya no aceptamos solicitudes de pull request para la sección de Actualizaciones de Proyectos/Herramientas. Consulte aquí para más detalles: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

* [Lanzamiento: Roto v0.14.0!](https://community.nlnetlabs.nl/t/release-roto-v0-14-0/3511)
* [Octubre en Servo: subtítulos de vídeo y contenido inerte](https://servo.org/blog/2026/11/25/october-in-servo/)
* [Un nuevo nombre para ntpd-rs: Statime](https://trifectatech.org/blog/new-name-for-ntpd-rs-statime/)

### Observaciones/Pensamientos

* [Optimizando el siguiente solucionador de rasgos de Rustc](https://donsz.nl/blog/optimizing-rustcs-next-trait-solver)
* [Consejos para las próximas 100 GUI de Rust](https://linebender.org/blog/next-100-guis/)
* [Abolir el envenenamiento por cerradura](https://lucumr.pocoo.org/2026/11/25/poisoning/)
* [Mejoras en tiempo de compilación para derive(Debug)](https://yoyo-code.com/derive-debug-compile-time-improvements/)
* [El truco de semver no es retrocompatible si esperas](https://sgued.fr/blog/semver-trick-wait/)
* [Cómo detener una explosión de tipo genérico en Rust](https://edvong.com/stop-generic-type-explosion/)
* [Cómo Proton (Correo / VPN...) está reescribiendo sus aplicaciones multiplataforma en Rust para reducir costes y mejorar la seguridad de millones de personas](https://kerkour.com/rust-at-proton)
* [vídeo] [Registro de cambios de lanzamiento de Rust - 1.100](https://www.youtube.com/watch?v=fP2FiYfyzlk)
* [vídeo] [Del hardware a la interfaz humana: Construir dispositivos HID en Rust - Frank Lyaruu](https://www.youtube.com/watch?v=Hhtdf0bQBks)
* [vídeo] [Cuentos desde la Frontera de Rust Incrustada - Jonathan Pallant](https://www.youtube.com/watch?v=0M72XNQzkRU)
* [audio] [Axum con David Pedersen](https://netstack.fm/episodes/axum-with-david-pedersen)
* [audio] [Software embebido con Rust con David Cabanis](https://rustacean-station.org/episode/david-cabanis/)

### Guías de Rust

* [El estado de los asignadores en 2026 - ¡Por fin estabilizado!](https://cetra3.github.io/blog/state-of-allocators-2026-finally-stabilised/)
* [Rust Projects - Write an Interpreter - Versión 1.0.1](https://rust-projects-write-an-interpreter.github.io/)
* [RSPHP Parte 2: Herramientas de compilación](https://scherzer.dev/Blog/20261120-rsphp-build-tools)
* [Actualizaciones continuas en tellus: el código antiguo no puede aprender una forma nueva](https://heikoseeberger.de/2026-11-24-rolling-upgrades/)
* [Haz tu propia pintura](https://www.buildyourownpaint.com/en)
* [vídeo] [Nueve reglas para trabajo en tiempo de compilación con const fn por Carl Kadie](https://www.youtube.com/watch?v=KznFsjlPCbo)
* [vídeo] [serie] [Patrón de repositorio en Rust: fn asíncrono en rasgos, dyn vs genéricos, y el problema de envío (Axum + SQLx)](https://www.youtube.com/watch?v=zbglU7Ppv10)
* [vídeo] [Code Safari: uutils cp](https://www.youtube.com/watch?v=Yn4i4tRhOdU)

## Cajón de la semana

El crate de esta semana es [i_overlay](https://crates.io/crates/i_overlay), que proporciona un conjunto de operaciones geométricas sobre polígonos y cadenas de segmentos de línea que funcionan completamente con matemáticas enteras. 

¡Gracias a [Mikolaj Wielgus](https://users.rust-lang.org/t/crate-of-the-week/2704/1725) por la sugerencia! 

[Por favor, envíen vuestras sugerencias y votos para la próxima semana] [submit_crate]! 

[submit_crate]: https://users.rust-lang.org/t/crate-of-the-week/2704

## Llamadas para pruebas
Un paso importante para la implementación del RFC es que la gente experimente con el
implementación y dar retroalimentación, especialmente antes de la estabilización. 

Si eres un implementador de funciones y quieres que tu RFC aparezca en esta lista, añade un
etiqueta de 'llamada para pruebas' a tu RFC junto con un comentario que proporciona instrucciones de prueba y/o
orientación sobre qué aspecto(s) de la función necesitan pruebas. 

*Esta semana no se emitieron llamadas para realizar pruebas
[Rust](https://github.com/rust-lang/rust/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen), 
[Carga](https://github.com/rust-lang/cargo/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen), 
[Ruído](https://github.com/rust-lang/rustup/issues?q=state%3Aopen%20label%3Acall-for-testing%20state%3Aopen) o
[RFCs en lenguaje de Rust](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing%20state%3Aopen).* 

[Háganos saber](https://github.com/rust-lang/this-week-in-rust/issues) Si desea que su función se registre como parte de esta lista. 

### [RFCs](https://github.com/rust-lang/rfcs/issues?q=label%3Acall-for-testing)

### [Rust](https://github.com/rust-lang/rust/labels/call-for-testing)

### [Rustup](https://github.com/rust-lang/rustup/labels/call-for-testing)

Si eres un implementador de funciones y quieres que tu RFC aparezca en la lista anterior, añade la nueva 'llamada para pruebas'
etiqueta a tu RFC junto con un comentario que proporcione instrucciones de prueba y/o orientación sobre qué aspecto(s) de la función
Necesito pruebas. 

## Convocatoria a la participación; proyectos y ponentes

### CFP - Proyectos

Siempre quisiste contribuir a proyectos de código abierto pero no sabías por dónde empezar. 
Cada semana destacamos algunas tareas de la comunidad de Rust para que elijas y empieces. 

Algunas de estas tareas también pueden tener mentores disponibles; visita la página de tareas para más información. 

<!-- las CFP van aquí, usa este formato: * [nombre del proyecto - título del número](URL del número) -->
<!-- * [ - ]() -->
<!-- o si no hay ninguna, *No se presentaron convocatorias de participación esta semana.* -->
- *No se presentaron convocatorias de participación esta semana.* 

Si eres propietario de un proyecto Rust y buscas colaboradores, por favor envía tareas [aquí][directrices] o a través de un [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

[directrices]:https://github.com/rust-lang/this-week-in-rust?tab=readme-ov-file#call-for-participation-guidelines

### CFP - Eventos

¿Eres un ponente nuevo o experimentado buscando un lugar para compartir algo interesante? Esta sección destaca los eventos que se están organizando y están aceptando propuestas para unirse a su evento como ponente. 

<!-- las CFP van aquí, usa este formato: * [**nombre del evento**](URL a la CFP)| Fecha de cierre de la CFP en AAAA-MM-DD | ciudad, estado, país | Fecha del evento en AAAA-MM-DD -->
<!-- o si no se presentó ninguno - *No se presentaron convocatorias ni presentaciones esta semana.* -->
- *No se presentaron convocatorias ni presentaciones esta semana.* 

Si eres un organizador de eventos que desea ampliar el alcance de tu evento, por favor envía un enlace a la página web a través de [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

## Actualizaciones del Proyecto Rust

724 pull requests fueron [fusionadas en la última semana][fusionadas]

[fusionado]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-11-17..2026-11-24

#### Compilador
* [añadir pelusa contra nombres de parámetro duplicados en fns sin cuerpo](https://github.com/rust-lang/rust/pull/165366)
* [añadir visualizador de puntero ancho para LLDB](https://github.com/rust-lang/rust/pull/164975)
* [evita instanciar 'FnSig' cuando no sea necesario](https://github.com/rust-lang/rust/pull/165863)
* [evitar pases LLVM innecesarios cuando el búfer LTO fino es nulo](https://github.com/rust-lang/rust/pull/166084)
* ['ParamEnv' comprimidos para rasgos de marcadores comunes](https://github.com/rust-lang/rust/pull/165460)
* ['hir_typeck': propagar la salida de cierre asíncrona dentro de su cuerpo](https://github.com/rust-lang/rust/pull/161708)
* [insertar código de análisis de atributos](https://github.com/rust-lang/rust/pull/166385)
* [perf: eliminar caché en 'DeepResolverIgnoringRegions'](https://github.com/rust-lang/rust/pull/166384)
* [perf: separar computación de banderas y funciones internadas según 'TyKind'](https://github.com/rust-lang/rust/pull/165396)
* [compartir más información de depuración para funciones en línea](https://github.com/rust-lang/rust/pull/166140)

#### Biblioteca
* [núcleo: estabilizar 'float_bits_const'](https://github.com/rust-lang/rust/pull/166421)
* [fmt: mejorar 'Debug' para 'FormattingOptions'](https://github.com/rust-lang/rust/pull/166259)
* [implementa RangeIntersect en tipos 'core::range'](https://github.com/rust-lang/rust/pull/165618)
* [estabilizar 'char::is_case_ignorable', 'char::is_cased' y la función 'titlecase'](https://github.com/rust-lang/rust/pull/165434)
* [estabilizar 'nonzero_ops'sin marcar](https://github.com/rust-lang/rust/pull/164485)
* [inestablemente constify 'STD::p rocess::abort'](https://github.com/rust-lang/rust/pull/166194)

#### Carga
* [config: Add IncludeConfig](https://github.com/rust-lang/cargo/pull/17782)
* [config: '--config' usa la misma fusión de capas como archivos de configuración](https://github.com/rust-lang/cargo/pull/17780)
* [config: Manejar el análisis de teclas punteadas usando teclas TOML](https://github.com/rust-lang/cargo/pull/17770)
* [config: Mejorar el esquema de configuración implementando Serialize](https://github.com/rust-lang/cargo/pull/17762)
* [config: eliminar contexto de error de fusión de configuración redundante](https://github.com/rust-lang/cargo/pull/17769)
* [config: definición de mantener ganadora para lista no fusionable](https://github.com/rust-lang/cargo/pull/17766)
* [config: las capas se cargan igual que la carga fusionada](https://github.com/rust-lang/cargo/pull/17761)
* [config: listar la configuración no fusionada en orden de precedencia](https://github.com/rust-lang/cargo/pull/17773)
* [context: combinar archivos y '--config' como capas](https://github.com/rust-lang/cargo/pull/17775)
* [arreglar rutas largas en git checkout](https://github.com/rust-lang/cargo/pull/17752)
* [configuración: asegúrate realmente de que no haya comentarios](https://github.com/rust-lang/cargo/pull/17774)
* [soporte para wasm64-unknown-emscripten](https://github.com/rust-lang/cargo/pull/17620)

#### Rustdoc
* [añadir iconos emoji para inestable y obsoleto en los resultados de búsqueda](https://github.com/rust-lang/rust/pull/153746)
* [elementos asociados limpios en línea en su propio param-env](https://github.com/rust-lang/rust/pull/165699)
* [Corregir generación de índice de búsqueda: si el contenido de la caja no cambió, debería generar el mismo índice de búsqueda](https://github.com/rust-lang/rust/pull/166420)

#### Rustfmt
* [no duplicar los límites de texto cuando un comentario precede a la cláusula where](https://github.com/rust-lang/rustfmt/pull/6980)
* [have 'cfg_select!' doble corchete conciso y formato respeto a 'match_block_trailing_comma'](https://github.com/rust-lang/rustfmt/pull/7213)

#### Clippy
* [añadir un límite de recursión para evitar bloquearse con tipos recursivos asociados](https://github.com/rust-lang/rust-clippy/pull/18086)
* [corrigir 'single_match' sugiere erróneamente para comparar bools](https://github.com/rust-lang/rust-clippy/pull/16880)
* [sugerencia de corrección 'unused_async_trait_impl' para el tipo de retorno implícito de unidad](https://github.com/rust-lang/rust-clippy/pull/18101)
* ['unusual_byte_groupings': No lintis literales binarios](https://github.com/rust-lang/rust-clippy/pull/18104)

#### Analizador de Rust
* [añadir 'r?' @ghost sufijo PR Josh push](https://github.com/rust-lang/rust-analyzer/pull/23681)
* [mostrar adaptador iterador personalizado en encadenar inlayHints](https://github.com/rust-lang/rust-analyzer/pull/23549)
* [corregir 'extract_type_alias' para marcadores de posición const '_'](https://github.com/rust-lang/rust-analyzer/pull/22211)
* [desempeño cuadrático accidental en la inferencia de tipos](https://github.com/rust-lang/rust-analyzer/pull/23678)
* [permitir que 'notable_trait' atraiga args](https://github.com/rust-lang/rust-analyzer/pull/23685)
* [excluir las macro crates de proc de los cálculos de elementos lang por sus dependencias](https://github.com/rust-lang/rust-analyzer/pull/23689)
* [asegúrese de que los archivos de bloqueo copiados sean escribibles](https://github.com/rust-lang/rust-analyzer/pull/23688)
* [respetar 'is_workspace_member' por todas las cajas en rust-project.json](https://github.com/rust-lang/rust-analyzer/pull/23694)
* [introduce un hack para 'PartialEq' que atrae un cambio en el núcleo de la liberación](https://github.com/rust-lang/rust-analyzer/pull/23691)
* [ops: resolver 'artipacked' y 'template-injection'](https://github.com/rust-lang/rust-analyzer/pull/23594)
* [perf: almacenar en caché la marca al expandir MBE](https://github.com/rust-lang/rust-analyzer/pull/23709)

### Triaje de rendimiento del compilador Rust

Semana muy positiva con muchas mejoras en el sistema de tipografías, la generación de códigos, la información de depuración y la codificación. La mayor mejora llegó
quizá sorprendentemente por la actualización del submódulo de carga, porque la versión de carga cambió recientemente
El nivel predeterminado de DebugInfo para el perfil 'Dev' a 'Line-Tables-only'. 

Triaje realizado por **@panstromek**. 
Rango de revisiones: [6ca2b346.. 5debe6a1](https://perf.rust-lang.org/?start=6ca2b34602bf2f3591ffa7359c166b6409a44b0a&end=5debe6a1244452beced762385f88a51857a915fc&absolute=false&stat=instructions%3Au)

**Resumen**: 

| (instrucciones:u) | media | rango | conteo |
|:----------------------------------:|:-----:|:---------------:|:-----:|
| Regresiones ❌ <br /> (primarias) | 1,3% | [0,2%, 11,1%] | 65 |
| Regresiones ❌ <br /> (secundaria) | 4,1% | [0,2%, 12,1%] | 79 |
| Mejoras ✅ <br /> (primaria) | -5,2% | [-38,3%, -0,2%] | 136 |
| Mejoras ✅ <br /> (secundaria) | -3,4% | [-24,3%, -0,1%] | 172 |
| Todos ❌✅ (primarios) | -3,1% | [-38,3%, 11,1%] | 201 |


7 regresiones, 8 mejoras, 19 mixtas; 1 de ellas en rollups
235 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/panstromek/rustc-perf/blob/e92593db8a8ea7c091e1b6e673349297dd4d6f23/triage/2026/2026-11-23.md)

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
son los RFC que fueron aprobados para su implementación esta semana: 

* *No se aprobaron RFCs esta semana.* 

### Periodo de comentarios finales

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [emite lecturas falsas para indexar tras cada comprobación de límites](https://github.com/rust-lang/rust/pull/161857)
* [No emitir diagnósticos durante el análisis de atributos de pelusa previa a la expansión](https://github.com/rust-lang/rust/pull/164898)
* [Tipos FCP v2: Estabilización de sombra de objetos de superrasgo](https://github.com/rust-lang/rust/issues/162130)
* [no ignorar la ambigüedad durante la comprobación de tipo MIR](https://github.com/rust-lang/rust/pull/164055)
* [depurador: estabilizar desmapear rutas de recorte cargando archivos](https://github.com/rust-lang/rust/pull/163910)
* [Añadir #[rustc_edition_redirect]](https://github.com/rust-lang/rust/pull/160227)
* [Problema de seguimiento para NEON FCMA intrínsecos](https://github.com/rust-lang/rust/issues/117222)
* [Eliminar 'T: Enviar + Sincronizar' vinculado de 'Arc::d owncast'](https://github.com/rust-lang/rust/pull/161531)
* [Estabilización del ámbito de 'documentación' en 'rustc'](https://github.com/rust-lang/rust/issues/163896)

##### [Rust RFCs](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [RFC: Retención del registro](https://github.com/rust-lang/rfcs/pull/4016)

##### [Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [¡arreglar!: dejar de levantar los RLIBS ](https://github.com/rust-lang/cargo/pull/17715)
* [Problema de seguimiento para '-Zmem-stats'](https://github.com/rust-lang/cargo/issues/17577)

##### [Equipo de compiladores](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(solo MCPs)](https://forge.rust-lang.org/compiler/mcp.html)
* [Almacenar tipos compatibles con C en la especificación objetivo](https://github.com/rust-lang/compiler-team/issues/1050)

##### [Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Asignar presupuesto para pagar las funciones de zulip que necesitamos](https://github.com/rust-lang/leadership-council/issues/343)

*No se han introducido elementos en el Periodo final de comentarios esta semana para
[Equipo de idiomas](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Referencia lingüística](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen) o
[Directrices de código peligroso](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Cuéntanos si quieres que tus PR, Problemas de Seguimiento o RFC se rastreen como parte de esta lista. 

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* [Carta del equipo de seguridad](https://github.com/rust-lang/rfcs/pull/4032)
* [ci: Resolver la mayoría de los hallazgos de 'zizmor' a fecha de 'zizmor@1.32.0'](https://github.com/rust-lang/rfcs/pull/4031)

## Próximos eventos

Rusty Events entre 2026-11-25 - 2026-12-23 🦀

### Virtual
* 2026-11-26 | Virtual | [betterCode() Rust](https://rust.bettercode.eu/)
    * [**betterCode() Rust 2026**](https://rust.bettercode.eu/)
* 28-11-2026 | Virtual (Charlottesville, VA, EE. UU.) | [Encuentro de Charlottesville Rust](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Primeros pasos con el desarrollo de juegos en Rust and Bevy**](https://www.meetup.com/charlottesville-rust-meetup/events/317399210/)
* 2026-12-01 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Rust Maldito**](https://luma.com/omlooqv8)
* 2026-12-01 | Virtual | [ERNI](https://www.eventbrite.es/o/erni-30130841744)
    * [**Memoria-seguro por diseño: Cómo Rust refuerza la seguridad en medtech**](https://www.eventbrite.es/e/memory-safe-by-design-how-rust-strengthens-security-in-medtech-tickets-2003651953931)
* 2026-12-01 | Virtual (Londres, Reino Unido) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Reto de programación navideño - ¡Arrancad!**](https://www.meetup.com/women-in-rust/events/316993134/)
* 2026-12-02 | Virtual (Cardiff, GB) | [Rust y C++ Cardiff](https://www.meetup.com/rust-and-c-plus-plus-in-cardiff/events/)
    * [**Club de Libros de Sistemas Operativos: Intercambio de Políticas y Sistemas Completos de VM**](https://www.meetup.com/rust-and-c-plus-plus-in-cardiff/events/317485117/)
* 2026-12-02 | Virtual (Indianápolis, INS, EE. UU.) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - con distanciamiento social**](https://www.meetup.com/indyrs/events/317404144/)
* 2026-12-03 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/316907782/)
* 2026-12-04 | Híbrido (Moscú, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)
* 05-12-2026 | Virtual (Charlottesville, VA, EE. UU.) | [Encuentro de Charlottesville Rust](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Entidades, Componentes y Sistemas: Cómo Funcionan los Juegos de Bevy**](https://www.meetup.com/charlottesville-rust-meetup/events/317399385/)
* 06-12-2026 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: First Sunday**](https://www.meetup.com/dallasrust/events/316331278/)
* 2026-12-08 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Segundo martes**](https://www.meetup.com/dallasrust/events/310254767/)
* 2026-12-08 | Virtual (Londres, Reino Unido) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [** 👋 Puesta al día de la comunidad**](https://www.meetup.com/women-in-rust/events/316993086/)
* 2026-12-12-12 | Virtual (Charlottesville, VA, EE. UU.) | [Encuentro de Charlottesville Rust](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Construyendo un juego con Rust and Bevy: Juntando todo**](https://www.meetup.com/charlottesville-rust-meetup/events/317399435/)
* 2026-12-15 | Virtual (Washington, DC, EE. UU.) | [Rust DC](https://www.meetup.com/rustdc)
    * [**Rustful de mitad de mes**](https://www.meetup.com/rustdc/events/316916636/)
* 2026-12-16 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-17 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin/events/)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328457/)
* 2026-12-20 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust/events/)
    * [**Rust Deep Learning: Third Sunday**](https://www.meetup.com/dallasrust/events/316563036/)
* 2026-12-22 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust/events/)
    * [**Cuarto Martes Rust Bookclub**](https://www.meetup.com/dallasrust/events/310254766/)

### Asia
* 2026-12-12-12 | Bangalore, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore)
    * [**Encuentro de Rustacean de diciembre de 2026**](https://hasgeek.com/rustbangalore/december-2026-rustacean-meetup/)
* 2026-12-12-12 | Shah Alam, MY | [Encuentro de Rust Malaysia](https://discord.gg/Uz88bnZA3B)
    * [**Hack de fin de año (Rust Meetup diciembre 2026)**](https://forms.gle/2WPUZC3RVLXh21zP9)

### Europa
* 25-11-2026 | Ámsterdam, NL | [Grupo Rust Developers Amsterdam](https://www.meetup.com/rust-amsterdam-group)
    * [**Rust Meetup @ Reclamefolder**](https://www.meetup.com/rust-amsterdam-group/events/317381204/)
* 2026-11-25 | Dortmund, DE | [Rust Dortmund](https://www.meetup.com/rust-dortmund)
    * [**Taller Rust Ratatui in situ en Dortmund**](https://www.meetup.com/rust-dortmund/events/317393392/)
* 2026-11-26 | Berlín, DE | [Rust Berlin](https://www.meetup.com/rust-berlin/events/)
    * [**Rust Berlin Talks: The next generation**](https://www.meetup.com/rust-berlin/events/317497055/)
* 2026-11-26 | Berlín, DE | [Rust Berlin](https://www.meetup.com/rust-berlin/events/)
    * [**Rust Berlin on location 🏳️ 🌈 – Edición 020**](https://www.meetup.com/rust-berlin/events/317543387/)
* 2026-11-26 | Copenhague, DK | [Comunidad Copenhagen Rust](https://www.meetup.com/copenhagen-rust-community)
    * [**Rust meetup #73 patrocinado por Adapt!**](https://www.meetup.com/copenhagen-rust-community/events/317181792/)
* 2026-11-26 | Londres, Reino Unido | [Grupo de usuarios Rust London](https://www.meetup.com/rust-london-user-group)
    * [**Rust London x Zed**](https://www.meetup.com/rust-london-user-group/events/317253958/)
* 2026-11-26 | Manchester, Reino Unido | [Rust Manchester](https://www.meetup.com/rust-manchester)
    * [**Rust Manchester November Code Night**](https://www.meetup.com/rust-manchester/events/317222338/)
* 2026-11-26 | Estocolmo, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Rust Meetup @Lovable**](https://www.meetup.com/stockholm-rust/events/317161063/)
* 2026-11-28 | Estocolmo, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Foro Fika de Ferris #32**](https://www.meetup.com/stockholm-rust/events/317458938/)
* 2026-11-30 | Augsburg, DE | [Rust Meetup Augsburg](https://rust-augsburg.github.io/meetup)
    * [**Rust Meetup #22**: Mert Yildiz: Sleepless in Tokio - Canaliza tu actor interior con Rust](https://rust-augsburg.github.io/meetup/Meetup_22.html)
* 2026-12-01 | Milano, MI, IT | [Rust Language Milan](https://www.meetup.com/rust-language-milano/events/)
    * [**Aplicaciones web en Rust con Dioxus & Axum**](https://www.meetup.com/rust-language-milan/events/317485676/)
* 2026-12-01 | París, FR | [Rust Paris](https://www.meetup.com/rust-paris)
    * [**Rust meetup #90**](https://www.meetup.com/rust-paris/events/316865676/)
* 2026-12-02 | Frankfurt, DE | [Rust Rhein-Main](https://www.meetup.com/rust-rhein-main)
    * [**De la curiosidad a la capacidad: crea tu propio enjambre de dispositivos**](https://www.meetup.com/rust-rhein-main/events/317186779/)
* 2026-12-02 | Colonia, DE | [Colonia Rust](https://www.meetup.com/rust-cologne-bonn/events/)
    * [**Rust in December: Streaming Glühwein**](https://www.meetup.com/rustcologne/events/317564826/)
* 2026-12-04 | Híbrido (Moscú, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)
* 2026-12-08 | Dresde, DE | [Rust Dresden](https://github.com/rust-dresden)
    * [**Meetup 4**](https://pretix.eu/rust-dresden/on-location-4/)
* 2026-12-08 | München, DE | [Rust Munich](https://www.meetup.com/rust-munich/events/)
    * [**Rust Munich 2026 / 4 - Noche de Hacking**](https://www.meetup.com/rust-munich/events/317565563/)
* 2026-12-10 | Copenhague, DK | [Comunidad Copenhagen Rust](https://www.meetup.com/copenhagen-rust-community/events/)
    * [**Rust Hack Night #13: Advent of Code, patrocinado por PROSA**](https://www.meetup.com/copenhagen-rust-community/events/317468202/)
* 2025-11-13 | Genebra, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Ginebra**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 22-12-2026 | Leipzig, SN, DE | [Rust - Programación de sistemas modernos en Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/)
    * [**Tema por determinar**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### Norteamérica
* 28-11-2026 | Boston, MA, EE. UU. | [Encuentro con Boston Rust](https://www.meetup.com/bostonrust)
    * [**Almuerzo de South Station Rust, 28 de noviembre**](https://www.meetup.com/bostonrust/events/316924412/)
* 03-12-2026 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**Social mensual de diciembre**](https://www.meetup.com/rust-montreal/events/317415310/)
* 2026-12-04 | Nueva York, NY, EE. UU. | [Rust NYC](https://www.meetup.com/rust-nyc)
    * [**Rust NYC: The UnConf 2026.**](https://www.meetup.com/rust-nyc/events/317259308/)
* 2026-12-04 | Nueva York, NY, EE. UU. | [Mujeres en Rust](https://www.meetup.com/women-in-rust)
    * [**👋Women in Rust x Rust NYC UnConf 2026**](https://www.meetup.com/women-in-rust/events/317383331/)
* 15-12-2026 | San Francisco, CA, EE. UU. | [Grupo de Estudio sobre el Rust de San Francisco](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Hackeo de Rust en persona**](https://www.meetup.com/san-francisco-rust-study-group/events/315783990/)
* 2026-12-16 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)

Si estás organizando un evento de Rust, por favor añéguelo al [calendario] para obtener
Se menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Equipo de la Comunidad de Rust][comunidad] para obtener acceso. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Empleos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1xzlbqp/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> Buenas noticias, malas noticias en situación. 
>
> Buenas noticias: tengo que publicar el equivalente a 3 entradas de blog en cargo-semver-checks. 
> Malas noticias: significa que Rust está *mucho más maldito* de lo que todos supimos jamás.' 

– [Predrag Gruevski en Mastodon](https://hachyderm.io/@predrag/117672539151294123)

A pesar de la lamentable falta de sugerencias, llogiq adora a Rust maldito está bastante satisfecho con su elección. 

[¡Por favor, envíen citas y voten para la próxima semana!](https://users.rust-lang.org/t/twir-quote-of-the-week/328)

Esta semana en el Rust está editado por: 

* [Nellshamrell](https://github.com/nellshamrell)
* [llogiq](https://github.com/llogiq)
* [ericseppanen](https://github.com/ericseppanen)
* [extrawurst](https://github.com/extrawurst)
* [U007D](https://github.com/U007D)
* [MarianeGoldin](https://github.com/mariannegoldin)
* [bdillo](https://github.com/bdillo)
* [opeolluwa](https://github.com/opeolluwa)
* [bnchi](https://github.com/bnchi)
* [KannanPalani57](https://github.com/KannanPalani57)
* [tzilista](https://github.com/tzilist)

*El alojamiento de listas de correo está patrocinado por [The Rust Foundation](https://foundation.rust-lang.org/)* 

<small>[Debatir en r/rust](https://www.reddit.com/r/rust/comments/1y69l2r/this_week_in_rust_679/)</small>