---
title: "Esta semana en Rust #138"
number_of_week: 138
description: El crate de esta semana es ferridriver, una implementación de Rust de la API de automatización del navegador Playwright. 
date: 2026-12-16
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
* [Actualización del Consejo de Liderazgo (diciembre de 2026)](https://blog.rust-lang.org/inside-rust/2026/12/10/leadership-council-update/)

### Boletines
* [Rust Trends Número 89 - Las reescrituras de Rust se hicieron baratas. Demostrando que no lo hicieron](https://rust-trends.com/newsletter/rust-rewrites-got-cheap-proving-them-didn't/)

### Actualizaciones de proyectos/herramientas
* [GPUI tiene su propio repositorio](https://zed.dev/blog/gpui-own-repository)

<!-- NOTA IMPORTANTE: Ya no aceptamos solicitudes de pull request para la sección de Actualizaciones de Proyectos/Herramientas. Consulte aquí para más detalles: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

### Observaciones/Pensamientos
* [Rust Tokio Mutex vs Std Mutex: No se trata de rendimiento](https://pdiffley.dev/blog/rust_tokio_vs_std_mutex)
* [giong: el runtime asíncrono de Rust creado para la era del agente](https://giong.run/)
* [Por qué la elección de Rust vs-ir para tu capa de servicio de IA depende de una pregunta: ¿has medido una pausa en GC?](https://www.thenextgentechinsider.com/posts/why-the-rust-vs-go-choice-for-your-ai-serving-layer-depends-on-one-question-have-you-measured-a-gc-p)
* [Si no está roto, reescríbelo en Rust](https://www.linkedin.com/pulse/aint-broke-rewrite-rust-rohit-mugalya-a-r-bf2af)
* [¿Deberías unirte a los Rustaceans?](https://d3nzus.github.io/posts/should-you-join-the-rustaceans/)
* [Rust necesita descentralizarse](https://jyn.dev/rust-needs-to-decentralize/)
* [Contribuciones de IA a la política de software abierto y LLM de Rust](https://blog.jetbrains.com/rust/2026/12/09/rust-llm-policy/)
* [Open-source Infire: Lecciones de construir un motor de inferencia en Rust](https://blog.cloudflare.com/open-sourcing-infire/)
* [Asignadores de Rust multiplataforma: Por qué elegí mimalloc en lugar de jemalloc (+ simuladores espaciales)](https://vilgelm.com/blog/19-cross-platform-rust-allocators-why-i-chose-mimalloc-over/)
* [Primeros pasos con Rust y Embassy integrados](https://kerkour.com/embedded-rust-quickstart-embassy)

### Guías de Rust
* [Expandir macros de proc sin ejecutarlas](https://rust-glancer.github.io/blog/expanding-proc-macros-without-executing-them/)
* [Construyendo un motor de ajedrez en Rust: de una tesis inmadura a un bot de Lichess](https://www.printezisn.com/blog/post/building-a-chess-engine-in-rust/)
* [40 ms extra en cada solicitud Wi-Fi: iOS Nagle se encuentra con el ACK retardado de Linux](https://derrors.github.io/iphone-control/en/blog/linux-wifi-tcp-quickack)
* [vídeo] [Más actores con Tokio de Rafael Bachmann](https://www.youtube.com/watch?v=8yyt0HkpNJk)
* [Reemplazar a flume hizo que nuestros buzones de actores fueran más rápidos](https://heikoseeberger.de/2026-12-14-replacing-flume/)
* [RSPHP Parte 3: Macros basadas en C](https://scherzer.dev/Blog/20261215-rsphp-macros-c)
* [vídeo] [serie] [Construir una API de cartera en Rust — Parte 11: Hashing de contraseñas y autenticación JWT correctamente](https://www.youtube.com/watch?v=UKC7gNROOzE)

### Miscelánea
* [¿Rustifarianos o cRustacean? El Rust cobra cada vez más importancia en Linux](https://www.theregister.com/columnists/2026/12/12/rustifarians-or-crustacean-rust-grows-ever-more-important-in-linux/5316030)
* [Dots on Die: Medición y Optimización en Computaciones de CPU](https://pker.xyz/posts/simpleDots)

## Cajón de la semana

El crate de esta semana es [ferridriver](https://github.com/salamaashoush/ferridriver), una implementación de Rust de la API de automatización del navegador Playwright. 

¡Gracias a [Salama Ashoush](https://users.rust-lang.org/t/crate-of-the-week/2704/1738) por la autosugerencia! 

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

## Convocatoria a la participación - Eventos

¿Eres un ponente nuevo o experimentado buscando un lugar para compartir algo interesante? Esta sección destaca los eventos que se están organizando y están aceptando propuestas para unirse a su evento como ponente. 

<!-- las CFP van aquí, usa este formato: * [**nombre del evento**](URL a la CFP)| Fecha de cierre de la CFP en AAAA-MM-DD | ciudad, estado, país | Fecha del evento en AAAA-MM-DD -->
<!-- o si no se presentó ninguno - *No se presentaron convocatorias ni presentaciones esta semana.* -->

Si eres un organizador de eventos que desea ampliar el alcance de tu evento, por favor envía un enlace a la página web a través de [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

## Actualizaciones del Proyecto Rust

630 pull requests fueron [fusionadas en la última semana][fusionadas]

[fusionado]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-08..2026-12-15

#### Compilador
* [añadir sintaxis para operadores de reajuste temporal](https://github.com/rust-lang/rust/pull/166450)
* [borrowck: usa 'mir_def_id' en lugar de 'hir_id.owner.def_id' para 'typeck' en errores de mutabilidad](https://github.com/rust-lang/rust/pull/167028)
* [no permitir visibilidad en bloques const a nivel de elemento](https://github.com/rust-lang/rust/pull/167046)
* [Eliminación del movimiento MIR (1/6): Preparación MIR](https://github.com/rust-lang/rust/pull/163335)
* [sugiere 'const impl' en lugar de 'impl const' en E0379](https://github.com/rust-lang/rust/pull/167508)
* [sugiere 'else if' para 'elseif', 'elsif' y 'elif'](https://github.com/rust-lang/rust/pull/167098)

#### Biblioteca
* [intrínsecos primitivos de punto flotante 'rápido' obsoletos](https://github.com/rust-lang/rust/pull/167290)
* [elimina el asignador en 'Arc::into_inner' cuando quedan otros árbitros fuertes](https://github.com/rust-lang/rust/pull/167427)
* [ETS: estabilizar 'windows_unix_domain_sockets'](https://github.com/rust-lang/rust/pull/165089)

#### Carga
* [añadir campo 'disponibilidad' al esquema de índice](https://github.com/rust-lang/cargo/pull/17871)
* [tener en cuenta los vínculos simbólicos al recortar trazados](https://github.com/rust-lang/cargo/pull/17882)
* [evitar el error de Toutoc al duplicar objetos](https://github.com/rust-lang/cargo/pull/17906)
* ['builtin-dep': Añadir paquetes integrados de código fuente y sintético](https://github.com/rust-lang/cargo/pull/17888)
* ['cli': Añadir --debug CLI flag](https://github.com/rust-lang/cargo/pull/17830)
* ['config': habilita 'flatten_help' para 'cargo config'](https://github.com/rust-lang/cargo/pull/17909)
* [git cli resolve ref](https://github.com/rust-lang/cargo/pull/17881)
* ['http': eliminar el límite de versión SSL para Windows](https://github.com/rust-lang/cargo/pull/17868)
* [exporta la barra de progreso de estado usando una sola escritura](https://github.com/rust-lang/cargo/pull/17717)
* [prevenir recursión directa de herramientas](https://github.com/rust-lang/cargo/pull/17645)
* ['resolver': considerar la disponibilidad durante la resolución](https://github.com/rust-lang/cargo/pull/17883)
* ['yank': avisar cuando no haya una versión más reciente disponible](https://github.com/rust-lang/cargo/pull/17879)

#### Rustdoc
* [no añadas importaciones externas a 'inlined_foreigns' a menos que estén en línea](https://github.com/rust-lang/rust/pull/167553)
* [fusionar 'SharedContext' con 'Context'](https://github.com/rust-lang/rust/pull/167207)
* [renderizar campos inseguros en HTML](https://github.com/rust-lang/rust/pull/167022)
* [use el nombre correcto del elemento al insertar documentos con '::{self}'](https://github.com/rust-lang/rust/pull/167561)

#### Clippy
* ['digit_groupings': volver a cambiar la aplicabilidad a MachineApplicable](https://github.com/rust-lang/rust-clippy/pull/18238)
* ['large_futures': pelusa cuando el futuro es código de usuario pero el await es generado por macros](https://github.com/rust-lang/rust-clippy/pull/17698)
* [añadido comprobación MSRV (≥1.100.0) a 'empty_enums'](https://github.com/rust-lang/rust-clippy/pull/18249)
* [variante extendida de pelusa a mut de pelusa get_first también](https://github.com/rust-lang/rust-clippy/pull/18115)
* [corrige el cálculo de intervalo 'needunless-pass-by-ref-mut' para el tipo entre paréntesis](https://github.com/rust-lang/rust-clippy/pull/18129)
* [corrigir 'nonminimal_bool' y 'overly_complex_bool_expr' sugiriendo '|| ' sin paréntesis en cadenas let](https://github.com/rust-lang/rust-clippy/pull/18166)
* [arreglar 'ptr_arg' ICE cuando tienes vars de bound que escapan](https://github.com/rust-lang/rust-clippy/pull/18240)
* [corregir el error de sugerencia 'question_mark' cuando hay 'ref' o 'ref mut' en 'match'](https://github.com/rust-lang/rust-clippy/pull/18199)

#### Analizador de Rust
* [soporte flycheckWorkspace ejecutable en rust-project.json](https://github.com/rust-lang/rust-analyzer/pull/23781)
* [corrige 'rustc_private' activa el descubrimiento de macros cuando el nombre de la caja contiene '-'](https://github.com/rust-lang/rust-analyzer/pull/23816)
* [SCIP 'enclosing_range' debería ser léxicamente adjunto](https://github.com/rust-lang/rust-analyzer/pull/23819)
* [corrige pánico en 'self_' como nombre de parámetro](https://github.com/rust-lang/rust-analyzer/pull/23806)
* [reject rename en sentencias use con corchetes y estrellas](https://github.com/rust-lang/rust-analyzer/pull/23798)
* [configura el fallback de tipo nunca a '!'](https://github.com/rust-lang/rust-analyzer/pull/22127)
* [dos pequeñas mejoras en la perfección del árbol de tokens](https://github.com/rust-lang/rust-analyzer/pull/23827)

### Triaje de rendimiento del compilador Rust

Semana excelente para el rendimiento, con algunas mejoras significativas que lideraron
para promediar un 3,7% menos de instrucciones en los benchmarks primarios. 

Triaje realizado por **@simulacrum**. 
Rango de revisiones: [1a70eb84.. 5ec8cf47](https://perf.rust-lang.org/?start=1a70eb840fb8121ed6a80998b2c2d229a4db001a&end=5ec8cf47b045e3edffe3b65a1df6f3271c15833f&absolute=false&stat=instructions%3Au)

**Resumen**: 

| (instrucciones:u) | media | rango | conteo |
|:----------------------------------:|:-----:|:---------------:|:-----:|
| Regresiones ❌ <br /> (primaria) | -     | -               | 0 |
| Regresiones ❌ <br /> (secundaria) | 2,1% | [0,2%, 4,7%] | 18 |
| Mejoras ✅ <br /> (primaria) | -3,7% | [-39,1%, -0,6%] | 363 |
| Mejoras ✅ <br /> (secundaria) | -2,7% | [-60,2%, -0,3%] | 339 |
| Todos ❌✅ (primarios) | -3,7% | [-39,1%, -0,6%] | 363 |

3 regresiones, 9 mejoras, 7 mixtas; 3 de ellas en rollups
188 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/rust-lang/rustc-perf/blob/main/triage/2026/2026-12-13.md)

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
son los RFC que fueron aprobados para su implementación esta semana: 

* [ci: Resolver la mayoría de los hallazgos de 'zizmor' a fecha de 'zizmor@1.32.0'](https://github.com/rust-lang/rfcs/pull/4031)

### Periodo de comentarios finales

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [implementa 'PartialEq<VecDeque<U>>' para 'Vec<T>', '&[T]', '&mut [T]', '[T; N]', '&[T; N]' y '&mut [T; N]'](https://github.com/rust-lang/rust/pull/163753)
* [Registrar obligación wf por tipo de devolución de cierre](https://github.com/rust-lang/rust/pull/163365)
* ['JoinHandle::is_finished': compruebe si el hilo ha salido en Windows](https://github.com/rust-lang/rust/pull/167412)
* [JoinHandle: menciona que is_finished no tiene en cuenta los destructores TLS](https://github.com/rust-lang/rust/pull/167397)
* [conservar la fuente de prueba vinculada a alias cuando la fusión de candidatos es ambigua](https://github.com/rust-lang/rust/pull/166614)
* [Garantizar que el asignador global nunca se desenrolle](https://github.com/rust-lang/rust/pull/164200)
* [Corregir el análisis de cláusulas donde los alias de tipo y los elementos const](https://github.com/rust-lang/rust/pull/165256)
* [std: Mapeo 'ENOPROTOOPT' y 'WSAENOPROTOOPT' a 'No soportado' en lugar de 'Sin Categorizar'](https://github.com/rust-lang/rust/pull/167295)
* [Problema de seguimiento para 'OnceCell/Lock::get_mut_or_init'](https://github.com/rust-lang/rust/issues/121641)
* [fmt: Implementar 'Debug' para 'Formatter'](https://github.com/rust-lang/rust/pull/166245)
* [rustdoc: Simplificar el manejo de pestañas en el popover "Configuración"](https://github.com/rust-lang/rust/pull/165714)
* [Documento que indica que SocketAddrV6 flowinfo depende del sistema operativo](https://github.com/rust-lang/rust/pull/166789)
* [Corregir Command::spawn, Command::status y Command::exec que devolven el error InvalidInput cuando se añadió un env con byte nul interior y luego se eliminó/borró](https://github.com/rust-lang/rust/pull/165447)
* [Estabilizar característica 'unix_kill_process_group'](https://github.com/rust-lang/rust/pull/166442)
* [estabilizar 'Box::new_uninit_in' y 'Box::new_zeroed_in'](https://github.com/rust-lang/rust/pull/166148)
* [std: asignar la B_UNSUPPORTED de Haiku a ErrorKind::Unsupported](https://github.com/rust-lang/rust/pull/166184)

##### [Rust RFCs](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Carta del equipo de seguridad](https://github.com/rust-lang/rfcs/pull/4032)

##### [Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [fix(install)!: 'install.root' ahora siempre es relativo a la configuración](https://github.com/rust-lang/cargo/pull/17784)
* [corrección(config)!: No fusionar alias entre capas](https://github.com/rust-lang/cargo/pull/17844)
* [feat: estabilizar '-Cembed-metadata=no' como comportamiento predeterminado de RLIB](https://github.com/rust-lang/cargo/pull/17533)
* [min-publicación-edad: 1 caja tirada de todas las cajas no relacionadas](https://github.com/rust-lang/cargo/issues/17858)

##### [Equipo de compiladores](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(solo MCPs)](https://forge.rust-lang.org/compiler/mcp.html)
* [Añadir '-Z daemon' para mantener rustc funcionando como daemon para incremental](https://github.com/rust-lang/compiler-team/issues/1059)
* [Modo de compilación que recopila todo del archivo ejecutable](https://github.com/rust-lang/compiler-team/issues/1058)
* [Degradar 'i586-unknown-linux-{gnu,musl}' de nivel 2 a nivel 3](https://github.com/rust-lang/compiler-team/issues/1054)
* [Eliminar la indirecta adicional de punteros de la estática externa '#[linkage]](https://github.com/rust-lang/compiler-team/issues/1057)
* [constructores AST](https://github.com/rust-lang/compiler-team/issues/1056)
* [Añade '-Zunstable-target-features' y requírese que pase características inestables en '-Ctarget-feature'](https://github.com/rust-lang/compiler-team/issues/1055)

*No se han introducido elementos en el Periodo final de comentarios esta semana para
[Equipo de idiomas](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Referencia lingüística](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen) o
[Directrices de código peligroso](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Cuéntanos si quieres que tus PR, Problemas de Seguimiento o RFC se rastreen como parte de esta lista. 

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* [RFC: Índice de registro firmado](https://github.com/rust-lang/rfcs/pull/4041)
* [RFC: TUF (The Update Framework) Context](https://github.com/rust-lang/rfcs/pull/4038)
* [RFC: Repositorio TUF](https://github.com/rust-lang/rfcs/pull/4039)
* [RFC: manifiestos de canales TUF](https://github.com/rust-lang/rfcs/pull/4042)
* [RFC: índice de registro de árbol Merkle](https://github.com/rust-lang/rfcs/pull/4040)
* [RFC: TUF para rustup](https://github.com/rust-lang/rfcs/pull/4043)

### Objetivos del proyecto

Los Objetivos de Proyecto son una forma de hacer cambios en Rust. Te comprometes a hacer el trabajo y a proporcionar actualizaciones periódicas y te ayudaremos a emparejarte con revisores, expertos en el área e incluso con patrocinadores. ¿Tienes alguna idea que te gustaría seguir adelante, pero no sabes por dónde empezar? [Propone un nuevo objetivo](https://goals.rust-lang.org/how_to/propose_a_goal.html) o [habla con nosotros en Zulip](https://rust-lang.zulipchat.com/#narrow/channel/478266-goals.2Fmeta) ¡y te ayudaremos! 

#### Aceptado

* [Reflejo desde Wasm](https://goals.rust-lang.org/2026/reflect-from-wasm.html)
* [Extender la reflexión para análisis de código personalizado](https://goals.rust-lang.org/2026/extend-reflection-for-code-analysis.html)
* [Modelado de la divergencia posterior del registro](https://goals.rust-lang.org/2026/modeling-downstream-registry-divergence.html)

#### Propuesta

* [Añadir un objetivo para gestionar el programa de Objetivos](https://github.com/rust-lang/goals/pull/889)

#### Actualizado recientemente

* [Base arquitectónica para la evaluación del tiempo de expansión](https://github.com/rust-lang/goals/issues/620#issuecomment-7588800926)
* [Optimización asíncrona de máquina de estados](https://github.com/rust-lang/goals/issues/623#issuecomment-7309664179)
* [Desinfectante prestado](https://github.com/rust-lang/goals/issues/624#issuecomment-7320210396)
* [build-std](https://github.com/rust-lang/goals/issues/274#issuecomment-7386541021)
* [Seguir resolviendo bloqueadores de 'carga-semver-checks' para fusionarse con carga](https://github.com/rust-lang/goals/issues/104#issuecomment-7364406095)
* [crates.io endurecimiento contra los ataques a la cadena de suministro](https://github.com/rust-lang/goals/issues/816#issuecomment-7320022394)
* [Experimento de estilo de paso de diccionario](https://github.com/rust-lang/goals/issues/630#issuecomment-7387615321)
* [Especificación de Rust ejecutable de extremo a extremo](https://github.com/rust-lang/goals/issues/749#issuecomment-7387546200)
* [Genéricos de Const Completo](https://github.com/rust-lang/goals/issues/100#issuecomment-7418509406)
* [Tipos inmóviles y destructores garantizados](https://github.com/rust-lang/goals/issues/635#issuecomment-7418169362)
* [Implementar prototipo de espejado verificable](https://github.com/rust-lang/goals/issues/637#issuecomment-7403625005)
* [mínimo reflejo de tipo](https://github.com/rust-lang/goals/issues/406#issuecomment-7393374694)
* [Restricciones de región de próxima generación](https://github.com/rust-lang/goals/issues/621#issuecomment-7418930294)
* [Preparar TAIT + RTN para estabilización](https://github.com/rust-lang/goals/issues/646#issuecomment-7381337579)
* [Promoción del Front End Paralelo](https://github.com/rust-lang/goals/issues/121#issuecomment-7346513239)
* [Simplificar la configuración de IaC simpleinfra](https://github.com/rust-lang/goals/issues/820#issuecomment-7351229081)
* [Estabilizar el solucionador de rasgos de próxima generación](https://github.com/rust-lang/goals/issues/113#issuecomment-7418124493)

Propietarios de objetivos: ¿quieres ver tu objetivo listado aquí? Escribe una actualización \o/. 

## Próximos eventos

Rusty Events entre el 16-12-2026 - el 13-01-2027 🦀

### Virtual
* 2026-12-16 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-17 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328457/)
* 20-12-2026 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: Third Sunday**](https://www.meetup.com/dallasrust/events/316563036/)
* 22-12-2026 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Cuarto Martes Rust Bookclub**](https://www.meetup.com/dallasrust/events/310254766/)
* 2026-12-28 | Virtual | [Cot.rs](https://discord.cot.rs/)
    * [**Cot.rs Asamblea Municipal Mensual**](https://discord.gg/QJS9G4AKp?event=1483942519350759444)
* 2026-12-31 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317328460/)
* 2026-12-31 | Virtual (Gotemburgo, SE) | [Rust Göteborg](https://www.meetup.com/rustgbg)
    * [**¡Nos mudamos a las Reuniones Sociales de Gotemburgo y al Club Afterwork! Nuevo capítulo para nosotros🎉❤️**](https://www.meetup.com/rustgbg/events/317268585/)
* 2027-01-03 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: First Sunday**](https://www.meetup.com/dallasrust/events/316331279/)
* 2027-01-04 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Rust Maldito - Milan Šedivý**](https://luma.com/omlooqv8)
* 2027-01-05 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**ComChan: Un monitor serial trepidante con un TUI de plotter escrito en Rust - Vaishnav Sabari Girish**](https://luma.com/hzqn09bv)
* 2027-01-05 | Virtual (Londres, Reino Unido) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Sesión CFP de Rust Conferences**](https://www.meetup.com/women-in-rust/events/317045426/)
* 2027-01-06 | Virtual (Indianápolis, INA, EE. UU.) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - con distanciamiento social**](https://www.meetup.com/indyrs/events/317792309/)

### Europa
* 2026-12-17 | Bergen, NO | [Rust Bergen](https://www.meetup.com/bergen-rust-new-technology/events/)
    * [**Rust & AI: Show and Tell**](https://www.meetup.com/bergen-rust-new-technology/events/317552826/)
* 2026-12-19 | Estocolmo, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Foro Fika de Ferris #33**](https://www.meetup.com/stockholm-rust/events/317751018/)
* 22-12-2026 | Leipzig, DE | [Rust - Programación de sistemas modernos en Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig)
    * [**Tema por determinar**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### Norteamérica
* 2026-12-16 | Chicago, IL, EE. UU. | [Encuentro de Chicago Rust](https://www.meetup.com/chicago-rust-meetup)
    * [**Hora Feliz de Rust**](https://www.meetup.com/chicago-rust-meetup/events/317792757/)
* 2026-12-16 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-19 | Boston, MA, EE. UU. | [Encuentro Boston Rust](https://www.meetup.com/bostonrust)
    * [**Almuerzo de Lechmere Rust, 19 de diciembre**](https://www.meetup.com/bostonrust/events/317664732/)
* 2027-01-02 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, 2 de enero**](https://www.meetup.com/bostonrust/events/317664739/)
* 2027-01-07 | Saint Louis, MO, EE. UU. | [STL Rust](https://www.meetup.com/stl-rust)
    * [**Iteradores y transmisiones de Rust**](https://www.meetup.com/stl-rust/events/316900080/)
* 2027-01-09 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Allston Rust Lunch, 9 de enero**](https://www.meetup.com/bostonrust/events/317664743/)

Si estás organizando un evento de Rust, por favor añéguelo al [calendario] para obtener
Se menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Equipo de la Comunidad de Rust][comunidad] para obtener acceso. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Empleos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1xzlbqp/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> Y ahora tenemos un sistema de archivos completo, moderno y completo en Rust, 100% en Rust. Vaya. Por fin puedo trabajar en un lenguaje con un sistema de tipos real :)

– [Kent Overstreet en su blog](https://www.patreon.com/bcachefs/posts/and-now-we-are-178028089)

A pesar de la falta de sugerencias, llogiq está bastante satisfecho con su elección. 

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

<small>[Comenta en r/rust](https://www.reddit.com/r/rust/comments/1ymptj3/this_week_in_rust_682/)</small>