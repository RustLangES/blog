---
title: "Esta semana en Rust #136"
number_of_week: 136
description: El crate de esta semana es relativedelta. 
date: 2026-12-02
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

* [anunciando Rust 1.100.1](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/)

### Actualizaciones de proyectos/herramientas

<!-- NOTA IMPORTANTE: Ya no aceptamos solicitudes de pull request para la sección de Actualizaciones de Proyectos/Herramientas. Consulte aquí para más detalles: https://github.com/rust-lang/this-week-in-rust/issues/8575 -->

* [Presentamos a Laravel Rust](https://laravel.com/blog/introducing-laravel-for-rust)

### Observaciones/Pensamientos

* [Eliminación de asignaciones en Rust: desde sistemas embebidos hasta servidores de alto rendimiento](https://kerkour.com/rust-eliminating-allocations)
* [Migración de nuestra API de mensajes a Rust](https://www.anthropic.com/research/migrating-api-to-rust)
* [Benchmarking de frameworks GUI](https://blog.zortax.de/posts/benchmarking-gui-frameworks)
* [Prueba rasgos incoherentes en Rust estable hoy con Programación Genérica de Contexto (CGP)](https://contextgeneric.dev/blog/incoherent-rust-today/)
* [1.1.1.1 es un palíndromo](https://cachebag.sh/journal/palindrome/)

### Guías de Rust

* [Cómo eliminar "use xxx::p relude::*"](https://edvong.com/eliminate-prelude-imports/)
* [Dónde reside tu stack puede mover un benchmark en un 50%](https://heikoseeberger.de/2026-12-01-stack-position/)
* [Locomotora 1.3 para desarrolladores Laravel](https://dev.to/axvidev/loco-13-for-laravel-developers-sessions-retries-unique-jobs-and-notifications-side-by-side-4686)
* [vídeo] [Mejores prácticas de la API de Rust](https://youtu.be/M8NT8bw6oCg)
* [Implementando atómica de 128 bits en Cranelift](https://trifectatech.org/blog/implementing-128-bit-atomics-in-cranelift/)

### Miscelánea

* [Cómo funcionan los archivos WinHelp](https://quin.fyi/posts/how-winhelp-files-work.html)
* [vídeo] [El futuro de los sistemas no tripulados se construye sobre el Rust](https://www.youtube.com/watch?v=rRf8lLvQSqk)

## Cajón de la semana

El crate de esta semana es [relativedelta](https://crates.io/crates/relativedelta), una caja para reglas de fecha, compatible con [jiff](https://crates.io/crates/jiff) y [time](https://crates.io/crates/time). 

¡Gracias a [Tim Gorm Kaas-Rasmussen Olsen](https://users.rust-lang.org/t/crate-of-the-week/2704/1731) por la autosugerencia! 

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

## Convocatoria a la participación; proyectos y ponentes

### CFP - Proyectos

* [Actualización especial sobre esta sección](https://github.com/rust-lang/this-week-in-rust/issues/9074)

### CFP - Eventos

¿Eres un ponente nuevo o experimentado buscando un lugar para compartir algo interesante? Esta sección destaca los eventos que se están organizando y están aceptando propuestas para unirse a su evento como ponente. 

* [**PLRust '27** (Primer taller sobre exploración de lenguajes de programación en el Rust)](https://2027.programmingconference.org/home/plrust-2027), co-ubicado con ‹Programming› '27 | 2026-12-14 AoE (Fecha límite para propuestas de charla) | Kioto, Japón | 2027-03-15

<!-- las CFP van aquí, usa este formato: * [**nombre del evento**](URL a la CFP)| Fecha de cierre de la CFP en AAAA-MM-DD | ciudad, estado, país | Fecha del evento en AAAA-MM-DD -->
<!-- o si no se presentó ninguno - *No se presentaron convocatorias ni presentaciones esta semana.* -->

Si eres un organizador de eventos que desea ampliar el alcance de tu evento, por favor envía un enlace a la página web a través de [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

## Actualizaciones del Proyecto Rust

667 pull requests fueron [fusionadas en la última semana][fusionadas]

[fusionado]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-11-24..2026-12-01

#### Compilador
* [no lint 'drop_bounds', 'dyn_drop', 'trivial_bounds' ni const param nombres en elementos de macros externas](https://github.com/rust-lang/rust/pull/166634)
* [no pongas pelusa de 'non_camel_case_types', 'unused_parens', 'unused_braces' ni 'unused_qualifications' en elementos de macros externos](https://github.com/rust-lang/rust/pull/166682)
* [algunos ajustes y limpiezas de rendimiento en 'simplify_cfg'](https://github.com/rust-lang/rust/pull/166720)
* [descarga de GPU: kernels genéricos en una lib](https://github.com/rust-lang/rust/pull/166061)
* [perf: mejorar la búsqueda de elementos escaneados previamente en código muerto](https://github.com/rust-lang/rust/pull/166264)
* [perf: eliminar caché en 'TypeRelating'](https://github.com/rust-lang/rust/pull/166454)
* [rustc-lint: evitar asignación y reconstrucción de identes en 'find_duplicated_parameters'](https://github.com/rust-lang/rust/pull/166492)
* [almacenar extractos MIR en ThinVec](https://github.com/rust-lang/rust/pull/166759)

#### Biblioteca
* [núcleo: Constify the instable 'copy_from_str'](https://github.com/rust-lang/rust/pull/166488)
* [implementa 'OpenOptions::nofollow'](https://github.com/rust-lang/rust/pull/166355)
* [implementa 'Result::is_ok_or' y 'Result::is_err_or'](https://github.com/rust-lang/rust/pull/166741)
* [optimizar 'ArrayWindows::nth'](https://github.com/rust-lang/rust/pull/166663)
* [perf: eliminar una asignación innecesaria de 'char_iter.collect:<String>:()'](https://github.com/rust-lang/rust/pull/166729)
* [eliminar 'Box::into_boxed_slice'](https://github.com/rust-lang/rust/pull/166556)
* [la implementación de la parte de compartición retiene entre Vec y VecDeque](https://github.com/rust-lang/rust/pull/164252)
* [tiempo: añadir extractores de 'Duración' para unidades mayores que segundo](https://github.com/rust-lang/rust/pull/165624)

#### Carga
* [clean: No cuentes dos veces los enlaces duros cuando realmente limpies](https://github.com/rust-lang/cargo/pull/17805)
* [git: check out with CLI vía '-Zgit=checkout'](https://github.com/rust-lang/cargo/pull/17813)
* [git: ejecutar GC en primer plano para evitar la carrera](https://github.com/rust-lang/cargo/pull/17818)
* [perfiles: solo tablas de línea solo por noche](https://github.com/rust-lang/cargo/pull/17797)
* [script: Saltar una lista de materiales UTF-8 antes de analizar el material inicial](https://github.com/rust-lang/cargo/pull/17806)
* [elimina el soporte para el antiguo diseño 'build-dir'](https://github.com/rust-lang/cargo/pull/17827)
* [config: delegar 'Definition' origin en 'Origin' y precedencia en 'Scope'](https://github.com/rust-lang/cargo/pull/17822)
* [habilitar la terminal URL de RUSTC cada noche](https://github.com/rust-lang/cargo/pull/17772)
* [deja de animar a los rlibs](https://github.com/rust-lang/cargo/pull/17715)

#### Rustdoc
* [arreglar el resaltado de sintaxis 'impl MyTrait for !'](https://github.com/rust-lang/rust/pull/166538)
* [use fragmento de fuente para renderizar literales 'include_*'](https://github.com/rust-lang/rust/pull/166414)

#### Clippy
* ['needless_bool': no pongas pelusa cuando hay un atributo cfg](https://github.com/rust-lang/rust-clippy/pull/18147)
* ['non_zero_suggestions': no pelusas llamadas sin 'From::from'](https://github.com/rust-lang/rust-clippy/pull/18144)
* [arreglar 'inline_trait_bounds' dando una sugerencia errónea](https://github.com/rust-lang/rust-clippy/pull/18133)
* [mover todas las declaraciones de módulos de Lint a antes de su uso y otras declaraciones de módulo](https://github.com/rust-lang/rust-clippy/pull/18134)

#### Analizador de Rust
* [no forcejes capturar locales de parámetros de cierre asíncrono 'ref'](https://github.com/rust-lang/rust-analyzer/pull/23739)
* [maneja correctamente la anchura entera y la firmidad en intrínsecos consolidadas](https://github.com/rust-lang/rust-analyzer/pull/23680)
* [maneja archivos no UTF-8 de forma consistente](https://github.com/rust-lang/rust-analyzer/pull/23716)
* [normalizar terminaciones de línea durante 'VFS::set_file_contents'](https://github.com/rust-lang/rust-analyzer/pull/23332)
* [hir-expand: mejorar errores faltantes del expansor de proc-macro](https://github.com/rust-lang/rust-analyzer/pull/23726)

### Triaje de rendimiento del compilador Rust

Esta semana, volvemos a hacer benchmarks con la información de depuración 'completa' en lugar de 'solo tablas de líneas' para restaurar la cobertura de benchmark, 
provocando una regresión masiva que revierte la misma mejora que la semana pasada. 

Aparte de esto, es una semana relativamente tranquila, con algunas mejoras importantes y sin regresiones significativas. 
Algunas de las mejoras consistieron en eliminar dos cachés que ya no eran útiles, compartiendo información de depuración para funciones en línea, 
y nuevos retornos anticipados en el siguiente solucionador de rasgos. 

Triaje realizado por **@JonathanBrouwer**. 
Rango de revisiones: [5debe6a1.. b2238fc4](https://perf.rust-lang.org/?start=5debe6a1244452beced762385f88a51857a915fc&end=b2238fc4e6a5d91a6199868df5c3b75694832bd6&absolute=false&stat=instructions%3Au)

**Resumen**: 

| (instrucciones:u) | media | rango | conteo |
|:----------------------------------:|:-----:|:---------------:|:-----:|
| Regresiones ❌ <br /> (primaria) | 11,6% | [0,2%, 59,7%] | 59 |
| Regresiones ❌ <br /> (secundaria) | 9,9% | [0,2%, 30,6%] | 47 |
| Mejoras ✅ <br /> (primaria) | -0,7% | [-3,3%, -0,1%] | 135 |
| Mejoras ✅ <br /> (secundaria) | -1,9% | [-76,8%, -0,1%] | 168 |
| Todos ❌✅ (primarios) | 3,0% | [-3,3%, 59,7%] | 194 |


1 regresión, 13 mejoras, 14 mixtas; 5 de ellas en rollups
210 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/rust-lang/rustc-perf/blob/8324e06b6df77580833c61fb05caf849c42ada83/triage/2026/2026-11-30.md)

<!-- resultados de rendimiento van aquí -->

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
son los RFC que fueron aprobados para su implementación esta semana: 

* [Enlace al problema de seguimiento crates.io](https://github.com/rust-lang/rfcs/pull/4036)
* [RFC para eliminación limitada crates.io de versión de autoservicio](https://github.com/rust-lang/rfcs/pull/4015)
* [RFC: Retención del registro](https://github.com/rust-lang/rfcs/pull/4016)

### Periodo de comentarios finales

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [Usar lld por defecto en loongarch64-unknown-linux-gnu en todos los canales](https://github.com/rust-lang/rust/pull/166499)
* [Solucionar problemas conocidos de vida de alias](https://github.com/rust-lang/rust/pull/161154)
* [ETS: estabilizar windows_unix_domain_sockets](https://github.com/rust-lang/rust/pull/165089)
* [Añadir clon, PartialEq y EQ a FromUtf16Error para que coincidan con FromUtf8Error](https://github.com/rust-lang/rust/pull/165054)
* [emite lecturas falsas para indexar tras cada comprobación de límites](https://github.com/rust-lang/rust/pull/161857)

##### [Equipo de compiladores](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(solo MCPs)](https://forge.rust-lang.org/compiler/mcp.html)
* [Cambia el tipo de retorno de 'Ty::kind' de '&TyKind' a 'TyKind'](https://github.com/rust-lang/compiler-team/issues/1051)

*No se han introducido elementos en el Periodo final de comentarios esta semana para
[RFCs de Rust](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen), 
[Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Equipo de idiomas](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen), 
[Referencia lingüística](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen) o
[Directrices de código peligroso](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Cuéntanos si quieres que tus PR, Problemas de Seguimiento o RFC se rastreen como parte de esta lista. 

#### Problemas de seguimiento y PRs
<!-- Elimine el grupo de la sección "No se han introducido elementos en el periodo final de comentarios esta semana" y añada el(los) elemento(s) que hayan entrado en el periodo de comentario final: ##### [Grupo](URL del grupo) * [Título del elemento](URL del elemento) - para elementos de 'disposición-fusión', 'período-de comentario final', o * [disposición: aplazar] - para elementos 'disposición-posponer', 'período-comentario final', o * [disposición: cerrar] - para elementos 'disposición-cerrar' 'período-de-comentario final', * [disposición: no especificada]
  - cuando no se especifica 'disposición' o asegúrese de que el grupo forma parte de la sección "No Items Entered Final Comment Period for this week" *No Items entered Final Comment Period for [Rust RFCs](https://github.com/rust-lang/rfcs/labels/final-comment-period), [Cargo](https://github.com/rust-lang/cargo/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc), [Compilador Team](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20%20label%3Afinal-comment-period) [(solo MCPs)](https://forge.rust-lang.org/compiler/mcp.html), [Equipo de Idioma](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc+), [Referencia de Idioma](https://github.com/rust-lang/reference/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc), [Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period) o [Directrices de Código Inseguro](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen+label%3Afinal-comment-period+sort%3Aupdated-desc).* Infórmanos si deseas que tus PRs, Problemas de Seguimiento o RFCs sean rastreados como parte de esta lista. -->

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* [Corregir error tipográfico en las restricciones de représtamo del RFC 2094](https://github.com/rust-lang/rfcs/pull/4033)
* [Objetos soportados por compilador basados en oop_rs](https://github.com/rust-lang/rfcs/pull/4034)

## Próximos eventos

Rusty Events entre 2026-12-02 - 2026-12-30 🦀

### Virtual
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
* 2026-12-08 | Virtual (Londres, Reino Unido) | [Women in Rust](https://www.meetup.com/women-in-rust/events/)
    * [** 👋 Community Meet Up with Jana & Mara de RustWeek**](https://www.meetup.com/women-in-rust/events/316993086/)
* 2026-12-12-12 | Virtual (Charlottesville, VA, EE. UU.) | [Encuentro de Charlottesville Rust](https://www.meetup.com/charlottesville-rust-meetup)
    * [**Construyendo un juego con Rust and Bevy: Juntando todo**](https://www.meetup.com/charlottesville-rust-meetup/events/317399435/)
* 2026-12-12 | Híbrido (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Híbrido (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)
* 2026-12-12 | Híbrido (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Tucumán**](https://luma.com/6qoek9ub)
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
* 2026-12-28 | Virtual | [Cot.rs](https://discord.cot.rs/)
    * [**Cot.rs Asamblea Municipal Mensual**](https://discord.gg/QJS9G4AKp?event=1483942519350759444)

### Asia
* 2026-12-12-12 | Bangalore, IN | [Rust Bangalore](https://hasgeek.com/rustbangalore)
    * [**Encuentro de Rustacean de diciembre de 2026**](https://hasgeek.com/rustbangalore/december-2026-rustacean-meetup/)
* 2026-12-12-12 | Shah Alam, MY | [Encuentro de Rust Malaysia](https://discord.gg/Uz88bnZA3B)
    * [**Hack de fin de año (Rust Meetup diciembre 2026)**](https://forms.gle/2WPUZC3RVLXh21zP9)

### Europa
* 2026-12-02 | Frankfurt, DE | [Rust Rhein-Main](https://www.meetup.com/rust-rhein-main)
    * [**De la curiosidad a la capacidad: crea tu propio enjambre de dispositivos**](https://www.meetup.com/rust-rhein-main/events/317186779/)
* 2026-12-02 | Colonia, DE | [Colonia Rust](https://www.meetup.com/rust-cologne-bonn/events/)
    * [**Rust in December: Streaming Glühwein**](https://www.meetup.com/rustcologne/events/317564826/)
* 03-12-2026 | Oxford, GB | [Encuentro Oxford ACCU/Rust.](https://www.meetup.com/oxford-rust-meetup-group/events/)
    * [**No Simplemente Desempaquetarlas: Navegando 'Resultado<Regalo, Grinch>'**](https://www.meetup.com/oxford-rust-meetup-group/events/317578580/)
* 2026-12-04 | Híbrido (Moscú, RU) | [RustCon RU](https://rustcon.ru/)
    * [**RustCon 2026**](https://rustcon.ru/)
* 2026-12-08 | Dresde, DE | [Rust Dresden](https://github.com/rust-dresden)
    * [**Meetup 4**](https://pretix.eu/rust-dresden/on-location-4/)
* 2026-12-08 | München, DE | [Rust Munich](https://www.meetup.com/rust-munich/events/)
    * [**Rust Munich 2026 / 4 - Noche de Hacking**](https://www.meetup.com/rust-munich/events/317565563/)
* 2026-12-10 | Copenhague, DK | [Comunidad Copenhagen Rust](https://www.meetup.com/copenhagen-rust-community/events/)
    * [**Rust Hack Night #13: Advent of Code, patrocinado por PROSA**](https://www.meetup.com/copenhagen-rust-community/events/317468202/)
* 2026-12-10 | Genebra, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Ginebra**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 22-12-2026 | Leipzig, SN, DE | [Rust - Programación de sistemas modernos en Leipzig](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/)
    * [**Tema por determinar**](https://www.meetup.com/rust-modern-systems-programming-in-leipzig/events/313816504/)

### Norteamérica
* 03-12-2026 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**Social mensual de diciembre**](https://www.meetup.com/rust-montreal/events/317415310/)
* 2026-12-04 | Nueva York, NY, EE. UU. | [Rust NYC](https://www.meetup.com/rust-nyc)
    * [**Rust NYC: The UnConf 2026.**](https://www.meetup.com/rust-nyc/events/317259308/)
* 2026-12-04 | Nueva York, NY, EE. UU. | [Mujeres en Rust](https://www.meetup.com/women-in-rust)
    * [**👋Women in Rust x Rust NYC UnConf 2026**](https://www.meetup.com/women-in-rust/events/317383331/)
* 2026-12-10 | Lehi, UT, EE. UU. | [Utah Rust](https://www.meetup.com/utah-rust/events/)
    * [**¡Noche de charla de Rust Three for One!**](https://www.meetup.com/utah-rust/events/317606311/)
* 15-12-2026 | San Francisco, CA, EE. UU. | [Grupo de Estudio sobre el Rust de San Francisco](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Hackeo de Rust en persona**](https://www.meetup.com/san-francisco-rust-study-group/events/315783990/)
* 2026-12-16 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Rust Study/Hack/Hang-out**](https://www.meetup.com/vancouver-rust/events/315210235/)

### Sudamérica
* 2026-12-12 | Híbrido (San Carlos de Bariloche, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Bariloche**](https://luma.com/a46vcdf4)
* 2026-12-12 | Híbrido (Santa Fe, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Santa Fe**](https://luma.com/s6xjsts6)
* 2026-12-12 | Híbrido (San Miguel de Tucumán, AR) | [Oxidar Org](https://luma.com/user/oxidar)
    * [**Taller de Embebidos · Tucumán**](https://luma.com/6qoek9ub)

Si estás organizando un evento de Rust, por favor añéguelo al [calendario] para obtener
Se menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Equipo de la Comunidad de Rust][comunidad] para obtener acceso. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Empleos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1xzlbqp/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> > leí en algún sitio que incluso JK Rowling planea reescribir los libros de Harry Potter en Rust. 
>
> duda que alguna vez lograra pasar las escenas del giratiempo por el comprobador de préstamos sin envolver todo el tercer libro en bloques inseguros

– [/r/Miguel_Liste respondiendo a /u/ksceriath en r/rust](https://www.reddit.com/r/rust/comments/1y77rwn/serious_question/19tamm4eudfr5/)

¡Gracias a [Maciej Dziardziel](https://users.rust-lang.org/t/twir-quote-of-the-week/328/1852) por la sugerencia! 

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

<small>[Debatir en r/rust](https://www.reddit.com/r/rust/comments/1ybm9a7/this_week_in_rust_680/)</small>