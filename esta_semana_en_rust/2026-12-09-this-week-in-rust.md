---
title: "Esta semana en Rust #137"
number_of_week: 137
description: El crate de esta semana es rateguard, un limitador de velocidad distribuido rápidamente. 
date: 2026-12-09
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

### Fundación
* [Rust, criptografía postcuántica y tú](https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/)
* [Rebobinado de fin de año: RustConf 2026](https://rustfoundation.org/media/end-of-year-rewind-rustconf-2026/)

### Boletines
* [El Rustaceo Incrustado Número #86](https://www.theembeddedrustacean.com/p/the-embedded-rustacean-issue-86)
* [Este mes en Rust OSDev: noviembre de 2026 | Rust OSDev](https://rust-osdev.com/this-month/2026-11/)

### Observaciones/Pensamientos
* [Rust en producción: de sistemas embebidos a la nube](https://kerkour.com/rust-in-production-2026)
* [Un año de Apache DataSketches en Rust](https://www.tisonkun.io/posts/datasketches-rust/)
* [Fork Off: arreglando un antiguo error de la lona](https://xd009642.github.io/2026/12/07/fork-off-fixing-an-old-tarpaulin-bug/)
* [Encontrar errores de lógica sin oráculos de errores de propósito general](https://www.anthropic.com/research/finding-logic-bugs)
* [Un mes de Rust](https://tylerhillery.com/blog/a-month-of-rust/)
* [100+ estadísticas de Rust para 2027: Adopción, empleo y tendencias](https://serokell.io/blog/100-rust-statistics-for-2027-adoption-jobs-and-trends)
* [Si usas Tokio, deberías anular el asignador predeterminado](https://dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/)
* [Empezamos a mover nuestros puntos finales más concurridos a Laravel Rust](https://talivio.com/blog/we-started-moving-hot-paths-to-laravel-rust)
* [Reescribiendo el renderizador de tienda de Shopify en Rust (2026) - Shopify](https://shopify.engineering/rust)
* [Acelerando la oxidación con TPDE](https://technop.org/blog/tpde/)
* [vídeo] [Qué sigue para el sistema de tipos de Rust - lcnr | EuroRust 2026](https://www.youtube.com/watch?v=KwaHjopoDzo)
* [vídeo] [Lecciones de la creación de una biblioteca de procesamiento de tareas en segundo plano](https://www.youtube.com/watch?v=4y9G15hIFTw)
* [vídeo] [Inside Cloud Hypervisor: From KVM to a Running VM](https://www.youtube.com/watch?v=LykYE2HaRnI)

### Guías de Rust

* [Manejo de errores empresariales en Rust](https://blog.dolczyk.rocks/blogs/handling-business-errors-in-rust/)
* [Escribiendo Rust inseguro](https://andygauge.github.io/2026/12/07/writing-unsafe-rust.html)
* [Rust incrustado desde cero](https://rodrigodd.github.io/2026/12/05/rust-embedded-from-scratch.html)
* [Opt-in a nivel de tipo](https://heikoseeberger.de/2026-12-08-opt-in-at-the-type-level/)
* [No cortes tus trozos con Rust](https://bitfieldconsulting.com/posts/chop-bits-off)
* [¿Por qué me haces usar rasgos?](https://hemomorphic.alexblood.net/posts/why-are-you-making-me-use-traits/)
* [Lectura del acelerómetro del MacBook desde Rust, sin root ni aviso de permiso](https://dev.to/nothink_5df5c6106cd93acbd/reading-the-macbook-accelerometer-from-rust-without-root-or-a-permission-prompt-cce)
* [vídeo] [serie] [Construir una API de cartera en Rust — Parte 9: Transferencias seguras de dinero con transacciones](https://www.youtube.com/watch?v=_rgANGT5mQI)

### Miscelánea

* [Entrenador interactivo de cuestionarios de Rust: 120+ preguntas con explicaciones](https://eagle2000.space/en/rust-quiz/)

## Cajón de la semana

El crate de esta semana es [rateguard](https://github.com/donmiro/rateguard), un limitador de velocidad distribuido rápidamente. 

¡Gracias a [Vladimir Konov](https://users.rust-lang.org/t/crate-of-the-week/2704/1735) por la autosugerencia! 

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

641 solicitudes de pull fueron [fusionadas en la última semana][fusionadas]

[fusionado]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-01..2026-12-08

#### Compilador
* [añadir proyección MIR 'Wrap'](https://github.com/rust-lang/rust/pull/166666)
* [compruebe antes si no hay vars vinculadas para saltarse algún trabajo a anonimizar](https://github.com/rust-lang/rust/pull/166934)
* [comprobar privacidad en organismos de constancia anónimos](https://github.com/rust-lang/rust/pull/166791)
* [debuginfo: Optimizar visualizador 'enum' de MSVC](https://github.com/rust-lang/rust/pull/166015)
* [offload: maneja argumentos ignorados por ABI en el kernel lowering](https://github.com/rust-lang/rust/pull/166970)
* [descarga: soporte lanzamiento en liberación](https://github.com/rust-lang/rust/pull/166576)
* [optimizar 'fold_list'/'try_fold_list'](https://github.com/rust-lang/rust/pull/166972)
* [perf: los fragmentos más calientes en línea de 'InferCtxt::shallow_resolve'](https://github.com/rust-lang/rust/pull/167007)
* [perf: eliminar caché en 'Marker'](https://github.com/rust-lang/rust/pull/166610)
* [rechazar Reborrow impls sobre tipos con campos mut &'estáticos](https://github.com/rust-lang/rust/pull/165006)
* [eliminar el SVH del nombre del directorio de trabajo](https://github.com/rust-lang/rust/pull/167025)
* [psiquiatra 'collect_and_apply'](https://github.com/rust-lang/rust/pull/167027)
* [estabilizar '-Znext-solver=globalmente'](https://github.com/rust-lang/rust/pull/164209)
* [comprobación de filtración de soporte para nueva restricción de región de estilo](https://github.com/rust-lang/rust/pull/164350)
* ['trait_selection': Restaurar restricciones del solucionador de tipo op](https://github.com/rust-lang/rust/pull/163936)

#### Biblioteca
* [añadir 'FileExt::set_nonblocking' y 'OpenOptionsExt::nonblocking'](https://github.com/rust-lang/rust/pull/166774)
* [exponer el límite inferior de caracteres multibyte](https://github.com/rust-lang/rust/pull/166694)
* [formato integral de ruta rápida sin relleno ni prefijos](https://github.com/rust-lang/rust/pull/166692)
* [corrige 'Cycle::size_hint' para clones que difieren del original](https://github.com/rust-lang/rust/pull/166593)
* [corrigir la interacción entre 'io::copy' y 'Seek' en 'Take'](https://github.com/rust-lang/rust/pull/167059)
* [haz que 'Instantáneo' sea una 'Duración' firmada en todas las plataformas](https://github.com/rust-lang/rust/pull/158368)
* [optimizar 'Layout::repeat_packed'](https://github.com/rust-lang/rust/pull/166896)
* [optimizar 'PathKind::extend'](https://github.com/rust-lang/rust/pull/166964)
* [ampliar 'isize' a un tipo firmado en el respaldo 'carrying_mul_add'](https://github.com/rust-lang/rust/pull/166861)

#### Carga
* ['temporizaciones': estabilizar '-Zmem-stats'](https://github.com/rust-lang/cargo/pull/17826)
* ['compilar': En Mac, artefactos de enlace físico en lugar de copia](https://github.com/rust-lang/cargo/pull/17847)
* [añadir la función Jemalloc para usar Jemalloc como asignador de memoria de Cargo](https://github.com/rust-lang/cargo/pull/17851)
* [añadir soporte para duplicación de artefactos en build-dir](https://github.com/rust-lang/cargo/pull/17512)
* [reemplazar git2 oid](https://github.com/rust-lang/cargo/pull/17848)
* [bloqueos de unidades de toma para unidades de script de construcción](https://github.com/rust-lang/cargo/pull/17835)

#### Rustdoc
* [concatena correctamente partes de los doctests para no romper el desplazamiento de línea](https://github.com/rust-lang/rust/pull/166873)
* [mejorar la visualización de tuplas en HTML renderizado](https://github.com/rust-lang/rust/pull/167113)

#### Rustfmt
* [corregir modificaciones incorrectas de espacios en blanco en bloques de código no oxidados](https://github.com/rust-lang/rustfmt/pull/6615)
* [corregir arg incorrecto a versión de carga](https://github.com/rust-lang/rustfmt/pull/7289)
* [corrección: no colapses 'StructRest::Base' con 'ast::ExprKind::Range(None, _, _)'](https://github.com/rust-lang/rustfmt/pull/7299)
* [lint: ejecuta rustfmt para la línea en la prueba](https://github.com/rust-lang/rustfmt/pull/7286)
* [valor de configuración Properly Gate Style Edition 2027](https://github.com/rust-lang/rustfmt/pull/7271)

#### Clippy
* ['absolute_paths': no rellenar rutas en 'UseTree's] anidados(https://github.com/rust-lang/rust-clippy/pull/18164)
* ['unused_async_trait_impl': métodos inherentes a no pelusas](https://github.com/rust-lang/rust-clippy/pull/17970)
* ['vec_init_then_push': no sugieras 'mut' en el formulario de asignación](https://github.com/rust-lang/rust-clippy/pull/18192)
* [añadir una opción para ignorar cierres de línea única para 'implicit_return'](https://github.com/rust-lang/rust-clippy/pull/18050)
* [corregir 'default_numeric_fallback' para campos variantes con nombre 'enum'](https://github.com/rust-lang/rust-clippy/pull/18177)
* [arreglar el manejo de atributos de pelusa 'just_underscores_and_digits'](https://github.com/rust-lang/rust-clippy/pull/17852)

#### Analizador de Rust
* [evitar pánico en las ayudas de estructura/tupla cuando macro amplía el uso dos veces](https://github.com/rust-lang/rust-analyzer/pull/22586)
* [no excluir subelementos no visibles](https://github.com/rust-lang/rust-analyzer/pull/23692)
* [no ofrezcas 'unwrap_type_to_generic_arg' en referencias de rasgos](https://github.com/rust-lang/rust-analyzer/pull/23774)
* [Corregir el pánico en bucle de eventos debido a archivos de biblioteca](https://github.com/rust-lang/rust-analyzer/pull/23728)
* [arreglar Buscar todas las referencias en funciones privadas en archivos 'include!'](https://github.com/rust-lang/rust-analyzer/pull/23790)
* [resolver ruta para saltar rasgos en 'unwrap_type_to_generic_arg'](https://github.com/rust-lang/rust-analyzer/pull/23775)
* [macros: port to syn 3 and synstructure 0.14](https://github.com/rust-lang/rust-analyzer/pull/23760)
* [mostrar mensaje de cadena de herramientas desactualizada como notificación no modal](https://github.com/rust-lang/rust-analyzer/pull/23627)

### Triaje de rendimiento del compilador Rust

Esta semana cambiamos nuestros benchmarks para que por defecto se centren en el siguiente solucionador de rasgos, que recientemente inició su
Camino final hacia la estabilización. Esto ocultaba algunas mejoras reales, la mayor de ellas provenía de
[#166972](https://github.com/rust-lang/rust/pull/166972). 

Nótese que el rendimiento del siguiente solucionador de rasgos, que se dirige hacia la estabilización, es peor
que el rendimiento del solucionador antiguo en algunos casos, y mejor en otros. En los últimos meses, mucho
de trabajo de rendimiento ha llegado a mejorar el rendimiento de *ambos* solucionadores, lo que en parte
distorsiona los resultados. Esperamos que, una vez que el siguiente solucionador esté estabilizado, nos desbloquee para mejorar su rendimiento
Además, también eliminando la implementación del antiguo solucionador de rasgos. 

Triaje realizado por **@kobzol**. 
Rango de revisiones: [b2238fc4.. 1a70eb84](https://perf.rust-lang.org/?start=b2238fc4e6a5d91a6199868df5c3b75694832bd6&end=1a70eb840fb8121ed6a80998b2c2d229a4db001a&absolute=false&stat=instructions%3Au)

**Resumen**: 

| (instrucciones:u) | media | rango | conteo |
|:----------------------------------:|:------:|:----------------:|:-----:|
| Regresiones ❌ <br /> (primaria) | 9,5% | [0,2%, 118,7%] | 290 |
| Regresiones ❌ <br /> (secundaria) | 6,7% | [0,2%, 77,8%] | 283 |
| Mejoras ✅ <br /> (primaria) | -3,9% | [-13,8%, -0,3%] | 25 |
| Mejoras ✅ <br /> (secundario) | -12,8% | [-80,6%, -0,1%] | 47 |
| Todos ❌✅ (primario) | 8,4% | [-13,8%, 118,7%] | 315 |

4 regresiones, 10 mejoras, 18 mixtas; 2 de ellas en rollups
195 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/rust-lang/rustc-perf/blob/b95c89de4ed2910438685ebf8da9672d8557d937/triage/2026/2026-12-07.md). 

<!-- Utilice * [Título del ítem](URL del ítem) - o * *No se han aprobado RFC esta semana.* -->

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
son los RFC que fueron aprobados para su implementación esta semana: 

* [Corregir error tipográfico en las restricciones de représtamo del RFC 2094](https://github.com/rust-lang/rfcs/pull/4033)

### Periodo de comentarios finales

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [std: Mapeo 'ENOPROTOOPT' y 'WSAENOPROTOOPT' a 'No soportado' en lugar de 'Sin Categorizar'](https://github.com/rust-lang/rust/pull/167295)
* [implementa 'PartialEq<VecDeque<U>>' para 'Vec<T>', '&[T]', '&mut [T]', '[T; N]', '&[T; N]' y '&mut [T; N]'](https://github.com/rust-lang/rust/pull/163753)
* [Documento que indica que SocketAddrV6 flowinfo depende del sistema operativo](https://github.com/rust-lang/rust/pull/166789)
* [Corregir Command::spawn, Command::status y Command::exec que devolven el error InvalidInput cuando se añadió un env con byte nul interior y luego se eliminó/borró](https://github.com/rust-lang/rust/pull/165447)
* [Problema de seguimiento para 'OnceCell/Lock::get_mut_or_init'](https://github.com/rust-lang/rust/issues/121641)
* [Estabilizar característica 'unix_kill_process_group'](https://github.com/rust-lang/rust/pull/166442)
* [Garantizar que el asignador global nunca se desenrolle](https://github.com/rust-lang/rust/pull/164200)
* [fmt: Implementar 'Debug' para 'Formatter'](https://github.com/rust-lang/rust/pull/166245)
* [estabilizar 'Box::new_uninit_in' y 'Box::new_zeroed_in'](https://github.com/rust-lang/rust/pull/166148)
* [std: asignar la B_UNSUPPORTED de Haiku a ErrorKind::Unsupported](https://github.com/rust-lang/rust/pull/166184)
* [Allocador: Propiedad de memoria del documento, eliminar disjuntas](https://github.com/rust-lang/rust/pull/165921)
* [Añadir una forma volátil de write_bytes al lenguaje (opsem, lang)](https://github.com/rust-lang/rust/issues/167074)
* [Error cuando se usa '#[export_name]' en destinos inválidos](https://github.com/rust-lang/rust/pull/166351)
* [crear repr_c_enums_larger_than_int denegación por defecto y reporte-in-deps](https://github.com/rust-lang/rust/pull/166305)

##### [Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [min-publicación-edad: 1 caja tirada de todas las cajas no relacionadas](https://github.com/rust-lang/cargo/issues/17858)
* [fix(install)!: 'install.root' ahora siempre es relativo a la configuración](https://github.com/rust-lang/cargo/pull/17784)
* [corrección(config)!: No fusionar alias entre capas](https://github.com/rust-lang/cargo/pull/17844)
* [feat: estabilizar '-Cembed-metadata=no' como comportamiento predeterminado de RLIB](https://github.com/rust-lang/cargo/pull/17533)
* [GC: Rastrear y limpiar directorios de salida completos del espacio de trabajo](https://github.com/rust-lang/cargo/pull/17524)
* [feat(cli): Add --debug CLI flag ](https://github.com/rust-lang/cargo/pull/17830)

##### [Equipo de compiladores](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(solo MCPs)](https://forge.rust-lang.org/compiler/mcp.html)
* [Linux Alpha de nivel 3 con el backend GCC](https://github.com/rust-lang/compiler-team/issues/1052)
* [Eliminar código para las pruebas debuginfo-gdb en Android](https://github.com/rust-lang/compiler-team/issues/1053)

##### [Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Solicitud de presupuesto de proyecto 2027](https://github.com/rust-lang/leadership-council/issues/374)

*No se han introducido elementos en el Periodo final de comentarios esta semana para
[RFCs de Rust](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen), 
[Equipo de idiomas](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Referencia lingüística](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen) o
[Directrices de código peligroso](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Cuéntanos si quieres que tus PR, Problemas de Seguimiento o RFC se rastreen como parte de esta lista. 

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* *No se crearon RFCs nuevos ni actualizados esta semana.* 

## Próximos eventos

Rusty Events entre 2026-12-09 - 2027-01-06 🦀

### Virtual
* 2026-12-10 | Híbrido (Seattle, WA, EE. UU.) | [Grupo de usuarios de Seattle Rust](https://www.meetup.com/join-srug)
    * [**Encuentro SRUG (Grupo de Usuarios de Seattle Rust) de diciembre de 2026**](https://www.meetup.com/srug-dev/events/317745780/)
* 2026-12-10 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Más actores con Tokio - Rafael Bachmann**](https://luma.com/kt4bs294)
* 2026-12-12 | Híbrido (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Híbrido (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Tucumán**](https://luma.com/6qoek9ub)
* 2026-12-12 | Híbrido (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)
* 2026-12-12-12 | Virtual (Charlottesville, VA, EE. UU.) | [Encuentro de Charlottesville Rust](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Construyendo un juego con Rust and Bevy: Juntando todo (Parte 3)**](https://www.meetup.com/charlottesville-rust-meetup/events/317399435/)
* 2026-12-15 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**Rust autohospedado en un kernel personalizado - Kirill Maksimov**](https://luma.com/6idphg8e)
* 2026-12-15 | Virtual (Washington, DC, EE. UU.) | [Rust DC](https://www.meetup.com/rustdc)
    * [**Rustful de mitad de mes**](https://www.meetup.com/rustdc/events/316916636/)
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
* 2027-01-05 | Virtual (Londres, Reino Unido) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Sesión CFP de Rust Conferences**](https://www.meetup.com/women-in-rust/events/317045426/)
* 2027-01-06 | Virtual (Indianápolis, INA, EE. UU.) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - con distanciamiento social**](https://www.meetup.com/indyrs/events/wqzhftykccbjb/)

### Asia
* 2026-12-12-12 | Bangalore, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore)
    * [**Encuentro de Rustacean de diciembre de 2026**](https://hasgeek.com/rustbangalore/december-2026-rustacean-meetup/)
* 2026-12-12-12 | Shah Alam, MY | [Encuentro de Rust Malaysia](https://discord.gg/Uz88bnZA3B)
    * [**Hack de fin de año (Rust Meetup diciembre 2026)**](https://forms.gle/2WPUZC3RVLXh21zP9)

### Europa
* 2026-12-10 | Copenhague, DK | [Comunidad Copenhagen Rust](https://www.meetup.com/copenhagen-rust-community)
    * [**Rust Hack Night #13: Advent of Code, patrocinado por PROSA**](https://www.meetup.com/copenhagen-rust-community/events/317468202/)
* 2026-12-10 | Genebra, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Ginebra**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 11-12-2026 | Edimburgo, Reino Unido | [Rust and Friends](https://www.meetup.com/rust-edi)
    * [**Rust and Friends (café diurno)**](https://www.meetup.com/rust-and-friends/events/317712765/)
* 2026-12-17 | Bergen, NO | [Rust Bergen](https://www.meetup.com/bergen-rust-new-technology/events/)
    * [**Rust & AI: Show and Tell**](https://www.meetup.com/bergen-rust-new-technology/events/317552826/)
* 2026-12-19 | Estocolmo, SE | [Stockholm Rust](https://www.meetup.com/stockholm-rust)
    * [**Foro Fika de Ferris #33**](https://www.meetup.com/stockholm-rust/events/317751018/)
* 22-12-2026 | Leipzig, DE | [Rust - Programación de sistemas modernos en Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig)
    * [**Tema por determinar**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### Norteamérica
* 2026-12-10 | Híbrido (Seattle, WA, EE. UU.) | [Grupo de usuarios de Seattle Rust](https://www.meetup.com/join-srug)
    * [**Encuentro SRUG (Grupo de Usuarios de Seattle Rust) de diciembre de 2026**](https://www.meetup.com/srug-dev/events/317745780/)
* 2026-12-10 | Lehi, UT, EE. UU. | [Utah Rust](https://www.meetup.com/utah-rust)
    * [**¡Noche de charla de Rust Three for One!**](https://www.meetup.com/utah-rust/events/317606311/)
* 2026-12-12-12 | Boston, MA, EE. UU. | [Encuentro con Boston Rust](https://www.meetup.com/bostonrust)
    * [**Almuerzo Porter Square Rust, 12 de diciembre**](https://www.meetup.com/bostonrust/events/317664728/)
* 15-12-2026 | San Francisco, CA, EE. UU. | [Grupo de Estudio sobre el Rust de San Francisco](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Hackeo de Rust en persona**](https://www.meetup.com/san-francisco-rust-study-group/events/315783990/)
* 2026-12-16 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)
* 2026-12-19 | Boston, MA, EE. UU. | [Encuentro Boston Rust](https://www.meetup.com/bostonrust)
    * [**Almuerzo de Lechmere Rust, 19 de diciembre**](https://www.meetup.com/bostonrust/events/317664732/)
* 2027-01-02 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, 2 de enero**](https://www.meetup.com/bostonrust/events/317664739/)

### Sudamérica
* 2026-12-12 | Híbrido (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Híbrido (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Tucumán**](https://luma.com/6qoek9ub)
* 2026-12-12 | Híbrido (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)

Si estás organizando un evento de Rust, por favor añéguelo al [calendario] para obtener
Se menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Equipo de la Comunidad de Rust][comunidad] para obtener acceso. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Empleos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1xzlbqp/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> los autores de IEEE-754 deben haber oído a matemáticos franceses decir "cero es tanto positivo como negativo" y haber concluido que debe haber dos ceros. 

– [Tomek Czajka sobre usuarios de rust](https://users.rust-lang.org/t/why-does-is-positive-for-a-integer-return-false-for-0/143785/23)

¡Gracias a [Jonas Fassbender](https://users.rust-lang.org/t/twir-quote-of-the-week/328/1855) por la sugerencia! 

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

<small>[Comenta en r/rust](https://www.reddit.com/r/rust/comments/1yh8uro/this_week_in_rust_681)</small>