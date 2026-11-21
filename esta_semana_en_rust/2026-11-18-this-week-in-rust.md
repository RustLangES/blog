---
title: "Esta semana en Rust #134"
number_of_week: 134
description: El crate de esta semana es xdgen, una caja para la traducción de archivos de metainformación de AppStream vía fluido. 
date: 2026-11-18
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
* [Activando el frontend paralelo cada noche](https://blog.rust-lang.org/2026/11/16/enabling-parallel-frontend-on-nightly/)

### Fundación
* [Cómo la política está moldeando el desarrollo - Sintoniza el próximo JetBrains | Transmisión en directo de la Fundación Rust](https://rustfoundation.org/media/how-policy-is-shaping-development-tune-in-to-the-next-jetbrains-rust-foundation-livestream/)

### Boletines
* [Rust Trends Número 87 - Rust 1.100 lanza el tipo Never Type](https://rust-trends.com/newsletter/rust-1-100-ships-the-never-type/)

### Actualizaciones de proyectos/herramientas
* [Slint 1.19 Lanzado](https://slint.dev/blog/slint-1.19-released)
* [Jiff 1.0](https://burntsushi.net/jiff/)
* [Rust-Native Cross-Language ML Compiler Foundation](https://tvm.apache.org/2026/11/16/rust-native-cross-language-ml-compiler-foundation)

<!-- NOTA IMPORTANTE: Ya no aceptamos solicitudes de pull request para la sección de Actualizaciones de Proyectos/Herramientas. Consulte aquí para más detalles: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observaciones/Pensamientos
* [Cómo Rust me cambió como desarrollador](https://blog.startifact.com/posts/how-rust-changed-me/)
* [OpenCode Browse reescribió su herramienta de navegador en Rust: 97% menos memoria](https://bryarworld.com/tutorials/opencode-browse-rust-rewrite/)
* [El envenenamiento por mutex no es para todos](https://bertptrs.nl/2026/11/16/mutex-poisoning-is-not-for-everyone.html)
* [Rust en el kernel de Linux: líneas de código, inseguras y llamadas a C para cada versión desde la versión 6.1](https://rust-trends.com/linux-rust/)
* [Cómo saltarse la regla de los huérfanos de Rust](https://edvong.com/bypass-orphan-rule/)
* [La mayoría de los proyectos de Rust no incluyen las raíces de CA](https://blog.legoktm.com/2026/11/15/most-rust-projects-don't-bundle-ca-roots.html)
* [La criptografía moderna es rápida, así que no tienes excusa para seguir usando C y ensamblador](https://kerkour.com/rust-fast-cryptography)

### Guías de Rust
* [Interfaz de Funciones Extranjeras (FFI) en Rust, Parte 1: Cimientos Inseguros](https://tasarma.github.io/posts/ffi-part1/)
* [sccache: Dejar de compilar el mismo código de Rust una y otra vez](https://korntewin-b.medium.com/sccache-stop-compiling-the-same-rust-code-again-and-again-6ab2b584b3a7)
* [serie] [Codificación de TCP en el sistema de tipos de Rust, Parte 2: Los valores provisionales no son nuestros amigos](https://noahkawaguchi.com/blog/typenet-post-2/)
* [serie] [15 millones de servidores web en una sola VM - smoltcp, DPDK, AF_XDP](https://kapteko.com/15-million-webservers/)
* [vídeo] [Error de compilación en Rust 1.97 con Yoni Peleg](https://www.youtube.com/watch?v=-dNsUB7QRk4)

### Investigación
* [Rust en paz](https://calif.io/research/rust-in-peace)

## Cajón de la semana

El crate de esta semana es [xdgen](https://github.com/pop-os/xdgen), una caja para la traducción de archivos de metainformación de AppStream vía fluido. 

¡Gracias a [Sosthène Guédon](https://users.rust-lang.org/t/crate-of-the-week/2704/1720) por la sugerencia! 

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
* [AppBridge - [fácil] Añadir subcomando CLI 'appbridge delta' para inspeccionar el ahorro de bytes entre dos paquetes .appbridge](https://github.com/Kolgrim33/appbridge/issues/1)
* [AppBridge - [medio] Soporta generación y verificación real de pares de claves asimétricas Ed25519 para paquetes .appbridge](https://github.com/Kolgrim33/appbridge/issues/2)
* [trabajo de prensa - Matriz de hardware: ejecutar la suite de conformidad IPP contra impresoras reales](https://github.com/vindeckyy/presswork/issues/6)
* [presswork - Expandir la matriz de conformidad ipptool a los archivos .test anteriores restantes](https://github.com/vindeckyy/presswork/issues/7)
* [rightcommit - Añadir un ejemplo mínimo de flujo de trabajo de CI local](https://github.com/rightcommit/rightcommit/issues/11)
* [rightcommit - Añadir una prueba de regresión para la precedencia de Local CI Makefile](https://github.com/rightcommit/rightcommit/issues/13)
* [Rustidian - Haz que la Imagen de la App abra su bóveda de demostración en el primer lanzamiento](https://github.com/MasihMoafi/rustidian/issues/4)

<!-- o si no hay ninguna, *No se presentaron convocatorias de participación esta semana.* -->

Si eres propietario de un proyecto Rust y buscas colaboradores, por favor envía tareas [aquí][directrices] o a través de un [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

[directrices]:https://github.com/rust-lang/this-week-in-rust?tab=readme-ov-file#call-for-participation-guidelines

### CFP - Eventos

¿Eres un ponente nuevo o experimentado buscando un lugar para compartir algo interesante? Esta sección destaca los eventos que se están organizando y están aceptando propuestas para unirse a su evento como ponente. 

<!-- las CFP van aquí, usa este formato: * [**nombre del evento**](URL a la CFP)| Fecha de cierre de la CFP en AAAA-MM-DD | ciudad, estado, país | Fecha del evento en AAAA-MM-DD -->
<!-- o si no se presentó ninguno - *No se presentaron convocatorias ni presentaciones esta semana.* -->
*Esta semana no se presentaron convocatorias ni presentaciones esta semana.* 

Si eres un organizador de eventos que desea ampliar el alcance de tu evento, por favor envía un enlace a la página web a través de [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

## Actualizaciones del Proyecto Rust

616 pull requests fueron [fusionadas en la última semana][fusionadas]

[fusionado]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-11-10..2026-11-17

#### Compilador
* [evitar elevar lecturas no inicializadas en EarlyOtherwiseBranch](https://github.com/rust-lang/rust/pull/164864)
* [no sugieras 'as_deref' para un patrón de cortes en 'Err'](https://github.com/rust-lang/rust/pull/165406)
* [mejorar el diagnóstico de inferencia de índice](https://github.com/rust-lang/rust/pull/165979)
* [normalizar el tipo de campo simd antes de leer su longitud](https://github.com/rust-lang/rust/pull/166032)
* [Reflection: Refleja atributos de ADTs, campos y variantes](https://github.com/rust-lang/rust/pull/165810)
* [algunas limpiezas relacionadas con atributos](https://github.com/rust-lang/rust/pull/165872)
* [soporte para funciones anidadas con '#[offload_kernel]'](https://github.com/rust-lang/rust/pull/163077)
* [usar 2 hilos de frontend paralelos por defecto en los canales nocturnos y de desarrollo](https://github.com/rust-lang/rust/pull/162848)

#### Biblioteca
* [añadir 'allocator()' a 'vec_deque::IntoIter' y 'vec_deque::D rain'](https://github.com/rust-lang/rust/pull/165902)
* [alloc: añadir inestablemente 'Vec::repeat' y 'Vec::repeat_in'](https://github.com/rust-lang/rust/pull/164043)
* [no desbordes al redondear grandes tamaños de pila de hilos en Unix](https://github.com/rust-lang/rust/pull/165746)
* [implementa 'core::ops::FnAddr'](https://github.com/rust-lang/rust/pull/165412)
* [estabilizar 'int_from_ascii'](https://github.com/rust-lang/rust/pull/163696)

#### Carga
* ['config': Añadir un archivo de esquema generado](https://github.com/rust-lang/cargo/pull/17708)
* ['config': Iterar sobre el esquema de config.toml](https://github.com/rust-lang/cargo/pull/17714)
* ['trim-paths': sanear rutas de origen absolutas en la huella digital](https://github.com/rust-lang/cargo/pull/17556)
* [añadir soporte para el formato de salida 'no-gráficos' de 'annotate-snippets'](https://github.com/rust-lang/cargo/pull/17735)
* [compilar: cambiar el perfil de desarrollo a debug=lineas-y-tables-only](https://github.com/rust-lang/cargo/pull/17518)
* [seguimiento mtime de salida modificado](https://github.com/rust-lang/cargo/pull/17732)
* [prueba: añadir orden no ordenado a 'pub_priv::verify_mix_cargo_feature_z'](https://github.com/rust-lang/cargo/pull/17737)
* [ubicación unificada invoked.timestamp para unidades de script de compilación y compilación](https://github.com/rust-lang/cargo/pull/17718)

#### Rustdoc
* [evitar la inlinación de elementos extranjeros mediante reexportaciones glob llamadas '_'](https://github.com/rust-lang/rust/pull/165922)
* [correctamente filtrar deref impls en alias de tipo](https://github.com/rust-lang/rust/pull/166045)

#### Rustfmt
* [usa consistentemente "Comprobación de diferencia" a lo largo de todo el tiempo](https://github.com/rust-lang/rustfmt/pull/7251)
* [no dividir los destinos de enlace cuando 'wrap_comments' está habilitado](https://github.com/rust-lang/rustfmt/pull/7197)
* [arreglar problema de idempotencia con cadenas en bruto](https://github.com/rust-lang/rustfmt/pull/6696)
* [no dejes espacios en blanco tras de un elemento impl saltado](https://github.com/rust-lang/rustfmt/pull/6979)

#### Clippy
* ['missing_errors_doc': tipos de error nunca similares exentos](https://github.com/rust-lang/rust-clippy/pull/18060)
* [extiende 'assert_is_empty' para cubrir 'VecDeque'](https://github.com/rust-lang/rust-clippy/pull/17946)
* [arreglar la sugerencia 'single_match'/'single_match_else' para perder punto y coma](https://github.com/rust-lang/rust-clippy/pull/18017)
* [corrigir sugerencias incorrectas de 'unnecessary_literal_unwrap'](https://github.com/rust-lang/rust-clippy/pull/18049)

#### Analizador de Rust
* ['.for' añadir ref cuando solo ref impl into-iter](https://github.com/rust-lang/rust-analyzer/pull/23654)
* ['fn unsafe' completo tras 'const'](https://github.com/rust-lang/rust-analyzer/pull/23647)
* [no completar tipos cuando el rasgo está en el anclaje de tipo](https://github.com/rust-lang/rust-analyzer/pull/23649)
* [los valores grandes de U128 no deben constituir a flotantes negativos](https://github.com/rust-lang/rust-analyzer/pull/23638)
* [sustituye 'builtin #' por palabras clave forzadas](https://github.com/rust-lang/rust-analyzer/pull/23665)

### Triaje de rendimiento del compilador Rust

Una semana generalmente positiva, con mejoras que superan ampliamente
regresiones para una media de instrucciones del -1,1% en benchmarks primarios. 

Triaje realizado por **@simulacrum**. 
Rango de revisiones: [54d0b7ed.. 6ca2b346](https://perf.rust-lang.org/?start=54d0b7edad511e84181ad50ec8413ef10f93b367&end=6ca2b34602bf2f3591ffa7359c166b6409a44b0a&absolute=false&stat=instructions%3Au)

5 regresiones, 12 mejoras, 4 mixtas; 0 de ellas en rollups
147 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/rust-lang/rustc-perf/blob/main/triage/2026/2026-11-15.md)

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
son los RFC que fueron aprobados para su implementación esta semana: 

* [RFC: Const subrayado asociado](https://github.com/rust-lang/rfcs/pull/3527)

### Periodo de comentarios finales

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [depurador: estabilizar desmapear rutas de recorte cargando archivos](https://github.com/rust-lang/rust/pull/163910)
* [Estabilización del ámbito de 'documentación' en 'rustc'](https://github.com/rust-lang/rust/issues/163896)
* [Estabilizar 'char::is_case_ignorable', 'char::is_cased' y la función 'titlecase'](https://github.com/rust-lang/rust/pull/165434)
* [STD: Usa '_exit' para 'Proceso::Salida'](https://github.com/rust-lang/rust/pull/165125)
* [Añadir pelusa contra nombres de parámetros duplicados en fns sin cuerpo](https://github.com/rust-lang/rust/pull/165366)
* [Estabilizar 'nonzero_ops' sin marcar en la marca](https://github.com/rust-lang/rust/pull/164485)
* [Actualización de garantías 'PartialEq'/'PartialOrd' para comparaciones que coincidan con la realidad](https://github.com/rust-lang/rust/pull/164473)
* [Trasladar la validación de la pelusa al análisis de atributos](https://github.com/rust-lang/rust/pull/164918)
* [analizador: Atributos ambiguos de la puerta de características en expresiones (toma 2)](https://github.com/rust-lang/rust/pull/160235)
* [hacer conflicting_repr_hints un error grave](https://github.com/rust-lang/rust/pull/165238)
* [Vuelva a hacer que los atributos de diagnóstico desconocidos inseguros sean un error](https://github.com/rust-lang/rust/pull/165782)

##### [Equipo de compiladores](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(solo MCPs)](https://forge.rust-lang.org/compiler/mcp.html)
* [Promover powerpc64-unknown-linux-gnuelfv2 a nivel 2 con herramientas anfitrionas](https://github.com/rust-lang/compiler-team/issues/1049)

##### [Language Reference](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [documento que indica que la estática externa puede ser mayor que el tamaño declarado](https://github.com/rust-lang/reference/pull/2334)

*No se han introducido elementos en el Periodo final de comentarios esta semana para
[RFCs de Rust](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen), 
[Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Equipo de idiomas](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen) o
[Directrices de código peligroso](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Cuéntanos si quieres que tus PR, Problemas de Seguimiento o RFC se rastreen como parte de esta lista. 

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* [Carta constitutiva del equipo financiador](https://github.com/rust-lang/rfcs/pull/4029)

## Próximos eventos

Rusty Events entre 2026-11-18 - 2026-12-16 🦀

### Virtual
* 2026-11-18 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Escribiendo un firmware para el lector electrónico Xteink en Rust**](https://www.meetup.com/vancouver-rust/events/315210234/)
* 2026-11-19 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/316907781/)
* 2026-11-22 | Virtual (Bengaluru, India) | [Discord de Rust Incrustado](https://discord.com/invite/pvYY69PvyS)
    * [**Silicon Sundays 5: Haciendo un visor robot mono con 'no_std' Rust**](https://discord.gg/t9Cb2gjjq7?event=1563494405086904360)
* 2026-11-24 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Cuarto Martes Rust Bookclub**](https://www.meetup.com/dallasrust/events/310254769/)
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

### Asia
* 2026-12-12-12 | Bangalore, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore)
    * [**Encuentro de Rustacean de diciembre de 2026**](https://hasgeek.com/rustbangalore/december-2026-rustacean-meetup/)

### Europa
* 2026-11-19 | Aarhus, DK | [Rust Aarhus](https://www.meetup.com/rust-aarhus)
    * [**Noche de charlas en EIVA**](https://www.meetup.com/rust-aarhus/events/316938696/)
* 2026-11-19 | Bergen, NO | [Rust Bergen](https://www.meetup.com/bergen-rust-new-technology/events/)
    * [**Rust: FFI con C++ e Introducción a Async**](https://www.meetup.com/de-de/bergen-rust-new-technology/events/317045463/)
* 20-11-2026 - 21-11-2026 | Augsburg, DE | [Reunión de Rust en Augsburg](https://rust-augsburg.github.io/meetup)
    * [**Rust Incrustado con Embassy - Taller y Proyecto**](https://my.tuxedocomputers.com/event/embedded-rust-mit-embassy-workshop-und-projekttag-28/register)
* 2026-11-24 | Basilea, CH | [Rust Basel](https://www.meetup.com/rust-basel)
    * [**Rust Meetup #17 @ ERNI**](https://www.meetup.com/rust-basel/events/317258865/)
* 25-11-2026 | Ámsterdam, NL | [Grupo Rust Developers Amsterdam](https://www.meetup.com/rust-amsterdam-group)
    * [**Rust Meetup @ Reclamefolder**](https://www.meetup.com/rust-amsterdam-group/events/317381204/)
* 2026-11-25 | Dortmund, DE | [Rust Dortmund](https://www.meetup.com/rust-dortmund)
    * [**Taller Rust Ratatui in situ en Dortmund**](https://www.meetup.com/rust-dortmund/events/317393392/)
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
* 2026-12-01 | París, FR | [Rust Paris](https://www.meetup.com/rust-paris)
    * [**Rust meetup #90**](https://www.meetup.com/rust-paris/events/316865676/)
* 2026-12-02 | Frankfurt, DE | [Rust Rhein-Main](https://www.meetup.com/rust-rhein-main)
    * [**De la curiosidad a la capacidad: crea tu propio enjambre de dispositivos**](https://www.meetup.com/rust-rhein-main/events/317186779/)
* 2026-12-04 | Híbrido (Moscú, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)

### Norteamérica
* 2026-11-18 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Escribiendo un firmware para el lector electrónico Xteink en Rust**](https://www.meetup.com/vancouver-rust/events/315210234/)
* 18-11-2026 | San Francisco, CA, EE. UU. | [Rust del Área de la Bahía](https://luma.com/bayarearust)
    * [**Bay Area Rust - Noche Social**](https://luma.com/v0mxbgs8)
* 2026-11-21 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Winter Hill Rust Lunch, 21 de noviembre**](https://www.meetup.com/bostonrust/events/316924366/)
* 2026-11-21 | Minneapolis, MN, EE. UU. | [Encuentro de Minneapolis Rust](https://www.meetup.com/minneapolis-rust-meetup)
    * [**Happy Hour del Meetup de Minneapolis Rust Show**](https://www.meetup.com/minneapolis-rust-meetup/events/317401121/)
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

### Oceanía
* 2026-11-24 | Barton, AU | [Grupo de usuarios de Canberra Rust](https://www.meetup.com/rust-canberra)
    * [**Encuentro de noviembre**](https://www.meetup.com/rust-canberra/events/316907340/)

Si estás organizando un evento de Rust, por favor añéguelo al [calendario] para obtener
Se menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Equipo de la Comunidad de Rust][comunidad] para obtener acceso. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Empleos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1xzlbqp/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> **Presentador**: Uno de los peligros evidentes de la IA es que algún día podría reescribir todo el código en algún lenguaje de programación críptico que ningún humano es capaz de entender, simplemente porque la IA lo entiende mucho mejor y encuentra que trabajar con él es tan eficiente... 
>
> **Voz desde el pasillo**: "¿Te refieres a Rust?" 

– Personas desconocidas escuchadas durante una reunión

¡Gracias a [Bourumir](https://users.rust-lang.org/t/twir-quote-of-the-week/328/1848) por la sugerencia! 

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
* [alex-semenyuk](https://github.com/alex-semenyuk)

*El alojamiento de listas de correo está patrocinado por [The Rust Foundation](https://foundation.rust-lang.org/)* 

<small>[Debatir en r/rust](https://www.reddit.com/r/rust/comments/1y01pc6/this_week_in_rust_678/)</small>