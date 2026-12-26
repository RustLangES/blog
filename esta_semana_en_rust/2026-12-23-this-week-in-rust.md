---
title: "Esta semana en Rust #139"
number_of_week: 139
description: El crate de esta semana es rust-actor-framework, un framework de actores tipado estáticamente. 
date: 2026-12-23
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
* [crates.io: Cambios en la API para versiones de caja](https://blog.rust-lang.org/2026/12/18/crates-io-api-crate-versions/)
* [Anunciando el rugido 1.29.4](https://blog.rust-lang.org/2026/12/17/Rustup-1.29.4/)
* [Gestión de programas en otoño de 2026](https://blog.rust-lang.org/inside-rust/2026/12/21/program-management-2026-fall/)

### Fundación
* [¡CFP está abierto!](https://rustfoundation.org/media/cfp-is-open/)

### Observaciones/Pensamientos
* [spectreTLC: Enseñando a un modelo de verificadores a darse prisa](https://akkeshavan.github.io/ak-webpage/blog/spectretlc-teaching-a-model-checker-to-hurry-up/)
* [Rust vs Go en 2026: Por qué ocurren las reescrituras y qué he medido](https://caverav.cl/posts/rust-vs-go-2026/)
* [Cómo acelerar el compilador Rust en diciembre de 2026](https://nnethercote.github.io/2026/12/22/how-to-speed-up-the-rust-compiler-in-december-2026.html)
* [2027 será un año decisivo para Rust](https://smallcultfollowing.com/babysteps/blog/2026/12/21/reflecting-on-2026/)
* [El coste creciente de asegurar hiper...](https://seanmonstar.com/blog/rising-cost-of-hyper-security/)
* [Optimizó el CUDA en un 18% con Rust normal](https://www.vectorware.com/blog/beating-cuda-with-ordinary-rust/)
* [Linux dio a mi probador de carga los núcleos más lentos: cinco lecciones sobre Rust y una sobre benchmarking](https://www.tag1.com/blog/goose-load-tester-slowest-cores/)
* [Apache Asyncband se gradua de la Incubadora ASF](https://www.tisonkun.io/posts/apache-asyncband-graduation/)
* [Introducción a cargo-ward: verificación estática determinista de seguridad para APIs de Rust](https://klarion.sh/blog/introducing-cargo-ward-static-security-verifier-for-rust)
* [Un sistema de plugins para Rust: Bibliotecas nativas vs lenguaje de scripting vs WebAssembly](https://kerkour.com/plugin-system-rust)

### Guías de Rust
* [vídeo] [RustCurious lección 13: Vidas en los tipos](https://www.youtube.com/watch?v=TQqLazjKhuo)
* [División del codegen LLVM de una caja de Rust entre servidores sin forkar rustc](https://shardc.dev/blog/splitting-rustc-llvm-cgus-across-servers/)
* [Macros declarativas de Rust: Consejos, trucos y herramientas](https://sigseis.dev/articles/2026/12/15)
* [Haciendo que la nieve se deposite en las ventanas de otras aplicaciones, en macOS y Windows, desde Rust](https://dev.to/nothink_5df5c6106cd93acbd/making-snow-settle-on-other-apps-windows-on-macos-and-windows-from-rust-5hb7)
* [Chat efímero de IA solo por RAM, pesos de modelos fijados por SHA y llaves de bóveda con control hardware en Rust](https://vahren.rall.digital/blog/ram-only-ai-and-pinned-weights-in-rust/)
* [Exportar .docx a PDF en 10-28 ms con Pure Rust](https://bitefoundry.dev/guides/pure-rust-docx-pdf-export-skrifa-krilla)
* [Escalar un simulador espacial de Rust con 100.000 estrellas: rayón vs tokio vs smol, emparejamiento de mimallocs y eliminación de congelaciones de fotogramas de 3,25 segundos](https://vilgelm.com/blog/30-scaling-a-100k-star-rust-space-sim-rayon-vs-tokio-vs-smol/)
* [Balanceadores de carga sin bloqueo que olvidan su estado](https://cab-ingenierie.com/en/labs/lock-free-load-balancers-stoa-gateway)
* [vídeo] [serie] [Construir una API de cartera en Rust — Parte 15: Trabajos en segundo plano con Tokio](https://www.youtube.com/watch?v=bGANe8rddgI)

### Investigación
* [Encuesta de usuarios de diésel](https://cryptpad.fr/form/#/2/form/view/p0lmiZqtL2DIAoraUh-ss+d8k-ABhWH5zn2Q9Ka1nNU/)

### Miscelánea
* [Rust SR-IOV & VFIO Infrastructure Coming For Linux 7.5](https://www.phoronix.com/news/Linux-7.5-Rust-SR-IOV-VFIO)

## Cajón de la semana

El crate de esta semana es [rust-actor-framework](https://crates.io/crates/rust-actor-framework), un framework de actores tipado estáticamente. 

¡Gracias a [Phil Skillwon](https://users.rust-lang.org/t/crate-of-the-week/2704/1750) por la autosugerencia! 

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

* [**RustConf 2027**](https://sessionize.com/rustconf-2027/) | 2027-02-16 | Vancouver, BC, Canadá y en línea | 2027-09-07 - 2027-09-10

Si eres un organizador de eventos que desea ampliar el alcance de tu evento, por favor envía un enlace a la página web a través de [PR to TWiR](https://github.com/rust-lang/this-week-in-rust) o contactando en [Bluesky](https://bsky.app/profile/thisweekinrust.bsky.social) o [Mastodon](https://mastodon.social/@thisweekinrust)! 

## Actualizaciones del Proyecto Rust

614 solicitudes de pull se han [fusionado en la última semana][fusionado]

[fusionado]: https://github.com/search?q=is%3Apr+org%3Arust-lang+is%3Amerged+merged%3A2026-12-15..2026-12-22

#### Compilador
* [añadir bandera inestable para emitir información de depuración para elementos enteros constantes de hasta 64 bits](https://github.com/rust-lang/rust/pull/166501)
* [corregir desbordamiento entero en 'StableHash'](https://github.com/rust-lang/rust/pull/167856)
* [solucionar problemas conocidos de vivencia de alias](https://github.com/rust-lang/rust/pull/161154)
* [corregir el análisis de cláusulas Where de alias de tipo y elementos const](https://github.com/rust-lang/rust/pull/165256)
* [¡Optimizaciones de 'include_str!'](https://github.com/rust-lang/rust/pull/167666)
* ['offload': añadir la opción 'LibOffload' para la bandera de descarga](https://github.com/rust-lang/rust/pull/167676)
* [pasada c variádica del complejo flotador](https://github.com/rust-lang/rust/pull/167231)
* [sugiere formato Rust para conversiones '!r' y '!s' en Python](https://github.com/rust-lang/rust/pull/167578)
* [sugiere 'Self' en lugar de 'self' en forma de parámetro sin nombre](https://github.com/rust-lang/rust/pull/167331)
* [sugerir anotaciones de tipo local a partir de contextos de retorno y bloque](https://github.com/rust-lang/rust/pull/167678)
* [sugiere intercambiar operandos '==' cuando estén involucrados literales sin sufijo](https://github.com/rust-lang/rust/pull/166178)
* [expresiones booleanas de apoyo en 'is_*_feature_detected!'](https://github.com/rust-lang/rust/pull/165619)
* ['typeck': almacenar 'node_types' en un 'IndexVec' en lugar de un 'HashMap'](https://github.com/rust-lang/rust/pull/167029)
* [tipos de vista: añadir una macro 'view_projection! ()'](https://github.com/rust-lang/rust/pull/166587)
* [view-types: rework field checking](https://github.com/rust-lang/rust/pull/167203)
* [view-types: enseña al comprobador de préstamos sobre los tipos de vista](https://github.com/rust-lang/rust/pull/167447)

#### Biblioteca
* [añadir la función asociada 'Box::into_inner_with_allocator'](https://github.com/rust-lang/rust/pull/166271)
* [añadir 'write_bytes_volatile'](https://github.com/rust-lang/rust/pull/167612)
* ['BinaryHeap': haz que 'clone_from' coincida con 'clon', suelta 'AllocatorNightly' encadenado ...](https://github.com/rust-lang/rust/pull/167617)
* [BPF: permitir todas las llamadas lib](https://github.com/rust-lang/rust/pull/165353)
* [números complejos: añadir soporte c-variádico en x86 y 'x86_64'](https://github.com/rust-lang/rust/pull/167706)
* [constantes f16b](https://github.com/rust-lang/rust/pull/167395)
* [corregir asignador olvidado en 'BTreeMap::clone'](https://github.com/rust-lang/rust/pull/167850)
* [corregir la validación inconsistente de rangos en BTreeMap y BTreeSet](https://github.com/rust-lang/rust/pull/167667)
* [arreglar 'Split{,Mut}::size_hint' overflow en las rebanadas ZST de longitud 'usize::MAX'](https://github.com/rust-lang/rust/pull/167303)
* [reflection: add 'TypeId::align'](https://github.com/rust-lang/rust/pull/167904)
* [reflection: add 'fn_def_to_code' method on TypeId](https://github.com/rust-lang/rust/pull/167381)
* [estabilizar 'once_cell_get_mut'](https://github.com/rust-lang/rust/pull/167851)

#### Carga
* ['build-analysis': tolerar eventos de registro desconocidos y razones sucias](https://github.com/rust-lang/cargo/pull/17941)
* ['config' añadir la tabla de alias al esquema](https://github.com/rust-lang/cargo/pull/17951)
* ['config': añadir 'struct' para la tabla de instalación](https://github.com/rust-lang/cargo/pull/17960)
* ['config': no combinar alias entre capas](https://github.com/rust-lang/cargo/pull/17844)
* ['config': corregir un error de esquema para progresar](https://github.com/rust-lang/cargo/pull/17955)
* [no eliminar archivos .dwo al borrar el 'out_dir'](https://github.com/rust-lang/cargo/pull/17950)
* ['lints': corregir 'unused_deps' falsos positivos y negativos](https://github.com/rust-lang/cargo/pull/17897)
* ['install': 'install.root' ahora siempre es relativo a la configuración](https://github.com/rust-lang/cargo/pull/17784)
* ['install': trata 'CARGO_INSTALL_ROOT' como otro entorno de configuración](https://github.com/rust-lang/cargo/pull/17952)
* [resolver: mantener bloqueados pero versiones demasiado nuevas](https://github.com/rust-lang/cargo/pull/17850)
* [no hacer que los archivos sean escribibles](https://github.com/rust-lang/cargo/pull/17949)

#### Rustdoc
* [arreglar visualización privada de reexportación](https://github.com/rust-lang/rust/pull/167623)
* [ocultar donde se encuentran las cláusulas 'T: [const Destruct]'](https://github.com/rust-lang/rust/pull/167123)
* [simplificar manejo de pestañas en el popover "Configuración"](https://github.com/rust-lang/rust/pull/165714)

#### Clippy
* ['cast_ptr_alignment': sugiere usar 'try_cast_aligned'](https://github.com/rust-lang/rust-clippy/pull/17864)
* [degradar 'new_instead_of_clear' a guardería](https://github.com/rust-lang/rust-clippy/pull/18257)
* [corregir la sugerencia 'iter_on_empty_collections' por 'Ninguna' con tipo especificado](https://github.com/rust-lang/rust-clippy/pull/18121)
* [hacer 'question_mark' para eliminar bloques redundantes cuando el ámbito exterior no se contamine](https://github.com/rust-lang/rust-clippy/pull/16936)
* [conservar las ubicaciones de los llamantes en las reescrituras de cierre](https://github.com/rust-lang/rust-clippy/pull/17720)

#### Analizador de Rust
* ['diagnósticos': divide 'TraitImplIncorrectSafety' en errores rustc distintos](https://github.com/rust-lang/rust-analyzer/pull/22463)
* [refactorizaciones de respaldo](https://github.com/rust-lang/rust-analyzer/pull/23834)
* [añadir 'Clonar' a algunos iteradores sobre 'la_arena::ArenaMap'](https://github.com/rust-lang/rust-analyzer/pull/23851)
* [corregir intervalos incorrectos para operadores en SCIP](https://github.com/rust-lang/rust-analyzer/pull/23859)
* [reordenar valor const completo de detalle tras la importación](https://github.com/rust-lang/rust-analyzer/pull/23870)
* [soporte literal de pasar el cursor en macro](https://github.com/rust-lang/rust-analyzer/pull/23876)
* [use errores corregidos en 'LowererCtx::p arent_arg'](https://github.com/rust-lang/rust-analyzer/pull/23865)

### Triaje de rendimiento del compilador Rust

Una semana relativamente tranquila, con las mejoras mayores causadas por un aumento en el 'smallvec' y por sustituir un HashMap por un IndexVec. 
Las regresiones en rustdoc se deben a la incorporación de un nuevo rasgo notable y se están estudiando. 

Triaje realizado por **@JonathanBrouwer**. 
Rango de revisiones: [5ec8cf47.. 361f5fbf](https://perf.rust-lang.org/?start=5ec8cf47b045e3edffe3b65a1df6f3271c15833f&end=361f5fbf3dfb9e552d9871f22b6633d0bdbcde50&absolute=false&stat=instructions%3Au)

**Resumen**: 

| (instrucciones:u) | media | rango | conteo |
|:----------------------------------:|:-----:|:---------------:|:-----:|
| Regresiones ❌ <br /> (primaria) | 0,4% | [0,1%, 1,0%] | 13 |
| Regresiones ❌ <br /> (secundaria) | 1,0% | [0,1%, 9,4%] | 50 |
| Mejoras ✅ <br /> (primaria) | -0,9% | [-23,6%, -0,2%] | 194 |
| Mejoras ✅ <br /> (secundario) | -2,3% | [-39,1%, -0,1%] | 172 |
| Todos ❌✅ (primarios) | -0,9% | [-23,6%, 1,0%] | 207 |


4 regresiones, 3 mejoras, 9 mixtas; 5 de ellas en rollups
196 comparaciones de artefactos realizadas en total

[Informe completo aquí](https://github.com/rust-lang/rustc-perf/blob/5efa305bf0723f32448f115c2256acdc3055123e/triage/2026/2026-12-21.md)

### [RFCs aprobados](https://github.com/rust-lang/rfcs/commits/main)

Los cambios en Rust siguen el proceso de Rust [RFC (solicitud de comentarios)](https://github.com/rust-lang/rfcs#rust-rfcs). Estos
son los RFC que fueron aprobados para su implementación esta semana: 

* [Carta del equipo de seguridad](https://github.com/rust-lang/rfcs/pull/4032)

### Periodo de comentarios finales

Cada semana, [el equipo](https://www.rust-lang.org/team.html) anuncia el 'periodo final de comentarios' para RFCs y PRs clave
que están tomando una decisión. Expresa tus opiniones ahora. 

#### Problemas de seguimiento y PRs

##### [Rust](https://github.com/rust-lang/rust/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [Rechazar claves de entorno no válidas](https://github.com/rust-lang/rust/pull/166899)
* [corrigir tipos 'core::ffi::*' para objetivos UEFI](https://github.com/rust-lang/rust/pull/166571)
* ['JoinHandle::is_finished': compruebe si el hilo ha salido en Windows](https://github.com/rust-lang/rust/pull/167412)
* [estabilizar definiciones c-variádicas en SPARC](https://github.com/rust-lang/rust/pull/167474)
* [Registrar obligación wf por tipo de devolución de cierre](https://github.com/rust-lang/rust/pull/163365)

##### [Rust RFCs](https://github.com/rust-lang/rfcs/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Carta constitutiva del equipo financiador](https://github.com/rust-lang/rfcs/pull/4029)

##### [Carga](https://github.com/rust-lang/cargo/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [min-publicación-edad: 1 caja tirada de todas las cajas no relacionadas](https://github.com/rust-lang/cargo/issues/17858)

##### [Equipo de compiladores](https://github.com/rust-lang/compiler-team/issues?q=label%3Amajor-change%20label%3Afinal-comment-period%20state%3Aopen) [(solo MCPs)](https://forge.rust-lang.org/compiler/mcp.html)
* [Añadir '-Z daemon' para mantener rustc funcionando como daemon para incremental](https://github.com/rust-lang/compiler-team/issues/1059)
* [Modo de compilación que recopila todo del archivo ejecutable](https://github.com/rust-lang/compiler-team/issues/1058)

##### [Consejo de Liderazgo](https://github.com/rust-lang/leadership-council/issues?q=state%3Aopen%20label%3Afinal-comment-period%20state%3Aopen)
* [Asignación inicial del presupuesto de proyecto 2027](https://github.com/rust-lang/leadership-council/issues/378)

##### [Directrices de Código Inseguro](https://github.com/rust-lang/unsafe-code-guidelines/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen)
* [¿Cuáles son los requisitos de validez de punteros/referencias anchas con cola 'dyn Trait'?](https://github.com/rust-lang/unsafe-code-guidelines/issues/516)

*No se han introducido elementos en el Periodo final de comentarios esta semana para
[Equipo de Idioma](https://github.com/rust-lang/lang-team/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen) o
[Referencia lingüística](https://github.com/rust-lang/reference/issues?q=is%3Aopen%20label%3Afinal-comment-period%20sort%3Aupdated-desc%20state%3Aopen).* 
Cuéntanos si quieres que tus PR, Problemas de Seguimiento o RFC se rastreen como parte de esta lista. 

### [RFCs nuevos y actualizados](https://github.com/rust-lang/rfcs/pulls)
* *No se crearon RFCs nuevos ni actualizados esta semana.* 

## Próximos eventos

Rusty Events entre 2026-12-23 - 20-01-2027 🦀

### Virtual
* 2026-12-21 - 2027-01-02 | Virtual | [Virtax](https://github.com/boxd-sh/virtax)
    * [**Hackathon Navideño de Virtax**](https://virtax.dev/hackathon/)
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
* 2027-01-04 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪 ](https://www.meetup.com/code-mavens)
    * [**Online: Maldito Rust - Milan Šedivý**](https://www.meetup.com/code-mavens/events/317894146/)
* 2027-01-05 | Virtual | [Rust 🦀 Maven](https://luma.com/rust-maven)
    * [**ComChan: Un monitor serial trepidante con un TUI de plotter escrito en Rust - Vaishnav Sabari Girish**](https://luma.com/hzqn09bv)
* 2027-01-05 | Virtual (Londres, Reino Unido) | [Women in Rust](https://www.meetup.com/women-in-rust)
    * [**Sesión CFP de Rust Conferences**](https://www.meetup.com/women-in-rust/events/317045426/)
* 2027-01-05 | Virtual (Tel Aviv-Yafo, IL) | [Code Mavens 🦀 - 🐍 - 🐪 ](https://www.meetup.com/code-mavens)
    * [**ComChan: Un monitor serial ultrarrápido con un TUI del plotter escrito en Rust**](https://www.meetup.com/code-mavens/events/317894159/)
* 2027-01-06 | Virtual (Indianápolis, INA, EE. UU.) | [Indy Rust](https://www.meetup.com/indyrs)
    * [**Indy.rs - con distanciamiento social**](https://www.meetup.com/indyrs/events/317792309/)
* 2027-01-14 | Virtual (Berlín, DE) | [Rust Berlin](https://www.meetup.com/rust-berlin)
    * [**Rust Hack and Learn**](https://www.meetup.com/rust-berlin/events/317822136/)
* 2027-01-17 | Virtual (Dallas, TX, EE. UU.) | [Encuentro de usuarios de Dallas Rust](https://www.meetup.com/dallasrust)
    * [**Rust Deep Learning: Tercer domingo**](https://www.meetup.com/dallasrust/events/316563689/)
* 2027-01-19 | Virtual (Washington, DC, EE. UU.) | [Rust DC](https://www.meetup.com/rustdc)
    * [**Rustful de mitad de mes**](https://www.meetup.com/rustdc/events/317792196/)
* 2027-01-20 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Estudio del Rust/Hack/Encuentro de Tiempo**](https://www.meetup.com/vancouver-rust/events/316292872/)

### Europa
* 2027-01-12 | Lucerna, CH | [Rust habla de Lucerna](https://rust-luzern.ch/)
    * [**Rust habla de Lucerna en ERNI**](https://rust-luzern.ch/)
* 2027-01-14 | Ginebra, CH | [Rust Geneva](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
    * [**Rust Meetup Ginebra**](https://www.posttenebraslab.ch/wiki/events/monthly_meeting/rust_meetup)
* 2027-01-19 | Zúrich, CH | [Rust Zürisee](https://www.meetup.com/rust-zurich)
    * [**Rust y Robótica**](https://www.meetup.com/rust-zurich/events/317759155/)

### Norteamérica
* 2027-01-02 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Chinatown Rust Lunch, 2 de enero**](https://www.meetup.com/bostonrust/events/317664739/)
* 2027-01-07 | Montréal, CA | [Rust Montréal](https://www.meetup.com/rust-montreal)
    * [**Social mensual de enero**](https://www.meetup.com/rust-montreal/events/317840011/)
* 2027-01-07 | Saint Louis, MO, EE. UU. | [STL Rust](https://www.meetup.com/stl-rust)
    * [**Iteradores y transmisiones de Rust**](https://www.meetup.com/stl-rust/events/316900080/)
* 2027-01-09 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Allston Rust Lunch, 9 de enero**](https://www.meetup.com/bostonrust/events/317664743/)
* 2027-01-16 | Boston, MA, EE. UU. | [Encuentro de Boston Rust](https://www.meetup.com/bostonrust)
    * [**Somerville Union Square Rust Lunch, 16 de enero**](https://www.meetup.com/bostonrust/events/317664747/)
* 2027-01-19 | San Francisco, CA, EE. UU. | [Grupo de Estudio sobre el Rust de San Francisco](https://www.meetup.com/san-francisco-rust-study-group)
    * [**Rust Hacking en Persona**](https://www.meetup.com/san-francisco-rust-study-group/events/317783097/)
* 2027-01-20 | Híbrido (Vancouver, CA) | [Vancouver Rust](https://www.meetup.com/vancouver-rust)
    * [**Estudio del Rust/Hack/Encuentro de Tiempo**](https://www.meetup.com/vancouver-rust/events/316292872/)

Si estás organizando un evento de Rust, por favor añéguelo al [calendario] para obtener
Se menciona aquí. Por favor, recuerda añadir también un enlace al evento. 
Envía un correo electrónico al [Equipo de la Comunidad de Rust][comunidad] para obtener acceso. 

[calendario]: https://www.google.com/calendar/embed?src=apd9vmbc22egenmtu5l6c5jbfc%40group.calendar.google.com
[comunidad]: mailto:community-team@rust-lang.org

## Empleos

Por favor, consulta el último [hilo de Quién está contratando en r/rust](https://www.reddit.com/r/rust/comments/1xzlbqp/official_rrust_whos_hiring_thread_for_jobseekers/)

# Cita de la semana

> Deberíamos pensar fuera de lo convencional para encontrar formas de mejorar radicalmente el tiempo de iteración y habilitar compilaciones distribuidas. 

– [Nicholas Matsakis en su blog](https://smallcultfollowing.com/babysteps/blog/2026/12/21/reflecting-on-2026/?utm_source=atom_feed)

Mira, lo entiendo, estáis todos completamente ocupados con los preparativos navideños, pero por favor, ayudad a este editor la semana que viene, ¿vale? 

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

<small>[Debatir en r/rust](https://www.reddit.com/r/rust/comments/1ys6sn5/this_week_in_rust_683/)</small>