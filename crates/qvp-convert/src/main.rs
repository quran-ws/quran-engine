use qvp_convert::mark_hands::Hands;
use qvp_convert::*;
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

use qvp_format::ornaments::OrnamentKind;

fn usage() -> ! {
    eprintln!(
        "usage:\n  qvp-convert svg2qvp <in.svg> <out.qvp> [words-index.json] [--mark-hands list.json]\n  qvp-convert qvp2svg <in.qvp> <out.svg> [ornaments.qvo ayah_mark,surah_header,page_frame,margin_frame[,labels]]\n  qvp-convert info <in.qvp>\n  qvp-convert batch <svg_dir> <out_dir> [words_index_dir] [--mark-hands list.json]\n  qvp-convert letters <letters_svg_dir> <words_svg_dir> <out_dir> [words_index_dir] [letters_index_dir]\n  qvp-convert zoom-levels <pages_dir> <out.rs> [--check]\n  qvp-convert ornaments <assets_dir> <out.qvo> [--redistributable] [--opening] [--style NAME]... [--kind KIND]...\n  qvp-convert ornaments-info <set.qvo>\n\nThe words index is the quran-svg bundle's index/by-page; batch finds it next to\n<svg_dir> when the argument is left out. The list of --mark-hands says which side marks the print\ndraws mirrored; it needs the words index, and must have the marks of each page.\n\nletters writes <out_dir>/NNN.qvl, the letter layer of each page, from the letters archive\nand the words archive. It finds the words index as batch does, and the letters index at\n<letters_svg_dir>/index/by-page. A missing index is an error. It removes every .qvl file\nin <out_dir> whose page did not convert in this run. With no page SVG in either\ndirectory, it stops with an error and removes nothing.\n\n<assets_dir> is a quran-assets checkout: catalog.json with the assets/ tree beside it.\n--redistributable keeps only assets whose licence is confirmed.\n--kind keeps one kind: surah-headers, page-frames, margin-frames, ayah-markers, labels (the\nletterings the page frames of the styles name) or opening-frames.\nornaments-info lists a set and ends with `redistributable: <n> of <total>`."
    );
    std::process::exit(2)
}

/// The kind `--kind` names: the catalogue's name for it, and `labels` for the lettering.
fn kind_named(name: &str) -> Option<OrnamentKind> {
    OrnamentKind::ALL.into_iter().find(|k| {
        if *k == OrnamentKind::Lettering {
            name == "labels"
        } else {
            name == k.catalog_type()
        }
    })
}

struct Done {
    svg_len: usize,
    qvp_len: usize,
    warnings: Vec<String>,
    page: qvp_format::PageData,
}

fn one(svg_path: &Path, out: &Path, words_index: Option<&Path>, hands: Option<&Hands>) -> Result<Done, String> {
    let svg = fs::read_to_string(svg_path).map_err(|e| format!("{}: {e}", svg_path.display()))?;
    let mut c = convert(&svg).map_err(|e| format!("{}: {e}", svg_path.display()))?;
    if let Some(ix) = words_index {
        let b = fs::read(ix).map_err(|e| format!("words index {}: {e}", ix.display()))?;
        attach_index(&mut c, &b).map_err(|e| format!("words index {}: {e}", ix.display()))?;
        if let Some(hands) = hands {
            let edition = json::Json::parse(&b).map_err(|e| format!("words index {}: {e}", ix.display()))?;
            mark_hands::attach(&mut c, edition.s("edition"), hands)
                .map_err(|e| format!("{}: mark hands: {e}", svg_path.display()))?;
        }
    } else if hands.is_some() {
        return Err(format!("{}: mark hands need the words index", svg_path.display()));
    }
    let bytes = qvp_format::encode(&c.page);
    fs::write(out, &bytes).map_err(|e| e.to_string())?;
    Ok(Done { svg_len: svg.len(), qvp_len: bytes.len(), warnings: c.report.warnings, page: c.page })
}

/// Exit with usage unless the subcommand got between `min` and `max` arguments.
fn expect_args(args: &[String], min: usize, max: usize) {
    let n = args.len().saturating_sub(2);
    if n < min || n > max {
        eprintln!("error: `{}` takes {min}..={max} arguments, got {n}\n", args[1]);
        usage();
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().collect();
    let hands = args.iter().position(|a| a == "--mark-hands").map(|at| {
        if !matches!(args.get(1).map(String::as_str), Some("svg2qvp" | "batch")) || at + 1 >= args.len() {
            usage();
        }
        let file = args.remove(at + 1);
        args.remove(at);
        let read = fs::read(&file).map_err(|e| e.to_string()).and_then(|b| mark_hands::parse(&b));
        read.unwrap_or_else(|e| {
            eprintln!("error: mark hands {file}: {e}");
            std::process::exit(1)
        })
    });
    if args.len() < 3 {
        usage();
    }
    match args[1].as_str() {
        "svg2qvp" => {
            expect_args(&args, 2, 3);
            let words_index = args.get(4).map(PathBuf::from);
            match one(Path::new(&args[2]), Path::new(&args[3]), words_index.as_deref(), hands.as_ref()) {
                Ok(d) => {
                    for x in d.warnings {
                        eprintln!("warn: {x}");
                    }
                    println!(
                        "{} → {} bytes ({:.1}x smaller)",
                        d.svg_len,
                        d.qvp_len,
                        d.svg_len as f64 / d.qvp_len as f64
                    );
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1)
                }
            }
        }
        "qvp2svg" => {
            expect_args(&args, 2, 4);
            let bytes = fs::read(&args[2]).expect("read qvp");
            if args.len() == 6 {
                // four ornament indices (ayah mark, surah header, page frame, margin frame), `-` for
                // none, and the bits of the labels to show
                let set = qvp_core::Ornaments::load(&fs::read(&args[4]).expect("read ornaments"));
                let set = std::sync::Arc::new(set.expect("decode ornaments"));
                let idx: Vec<u32> = args[5]
                    .split(',')
                    .map(|v| if v == "-" { u32::MAX } else { v.parse().expect("an ornament index or -") })
                    .collect();
                if !(4..=5).contains(&idx.len()) {
                    usage();
                }
                let mut page = qvp_core::Page::load(&bytes).expect("decode");
                let spec = qvp_core::DressSpec {
                    ayah_mark: idx[0],
                    surah_header: idx[1],
                    page_frame: idx[2],
                    margin_frame: idx[3],
                    labels: idx.get(4).copied().unwrap_or(0),
                    ..Default::default()
                };
                page.dress(&set, &spec).expect("the engine refused the spec");
                fs::write(&args[3], ornaments::dress_svg(&mut page)).expect("write svg");
            } else {
                expect_args(&args, 2, 2);
                let page = qvp_format::decode(&bytes).expect("decode");
                fs::write(&args[3], to_svg(&page).expect("to_svg")).expect("write svg");
            }
        }
        // the engine's shipped zoom steps: search every page, chain the pages together, write
        // the table the engine carries. `--check` rebuilds it and reports whether the committed
        // table still matches, which is what catches artwork or layout changes.
        "zoom-levels" => {
            expect_args(&args, 2, 3);
            let (pages_dir, out) = (PathBuf::from(&args[2]), PathBuf::from(&args[3]));
            let check = args.get(4).is_some_and(|a| a == "--check");
            let table = match zoom_levels::generate(&pages_dir) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1)
                }
            };
            if let Err(e) = zoom_levels::validate(&pages_dir, &table) {
                eprintln!("{e}");
                std::process::exit(1);
            }
            let text = zoom_levels::render(&table);
            if check {
                let have = fs::read_to_string(&out).unwrap_or_default();
                if have != text {
                    eprintln!(
                        "{} is stale: regenerate it with `cargo run -p qvp-convert --release -- zoom-levels {} {}`",
                        out.display(),
                        pages_dir.display(),
                        out.display()
                    );
                    std::process::exit(1);
                }
                println!("ok  {} zoom steps match {}", table.levels.len(), out.display());
            } else {
                fs::write(&out, &text).expect("write zoom table");
                println!(
                    "{}: {} pages, {} steps each",
                    out.display(),
                    table.levels.len(),
                    table.manifest.nominals.len()
                );
            }
        }
        "info" => {
            expect_args(&args, 1, 1);
            let bytes = fs::read(&args[2]).expect("read qvp");
            let p = qvp_format::decode(&bytes).expect("decode");
            println!(
                "page {} {}x{} quant=1/{} lines={} ayahs={} words={} paths={} decorations={} glyphs={} insts={} ops={}B strings={} total={}B",
                p.header.page, p.header.width, p.header.height, p.header.quant,
                p.lines.len(), p.ayahs.len(), p.words.len(), p.paths.len(), p.decorations.len(), p.glyphs.len(), p.insts.len(), p.ops.len(), p.strings.len(), bytes.len()
            );
        }
        "batch" => {
            expect_args(&args, 2, 3);
            let svg_dir = PathBuf::from(&args[2]);
            let out_dir = PathBuf::from(&args[3]);
            fs::create_dir_all(&out_dir).expect("mkdir");
            let words_index_dir = args.get(4).map(PathBuf::from).or_else(|| default_words_index(&svg_dir));
            let Some(words_index_dir) = words_index_dir else {
                eprintln!("error: no words index found next to {}", svg_dir.display());
                std::process::exit(1)
            };
            println!("words index: {}", words_index_dir.display());
            let mut files: Vec<PathBuf> = fs::read_dir(&args[2])
                .expect("read dir")
                .filter_map(|e| e.ok().map(|e| e.path()))
                // ._<file> is the AppleDouble sidecar macOS leaves beside a file; it carries
                // the extension and none of the drawing
                .filter(|p| p.extension().is_some_and(|x| x == "svg"))
                .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| !n.starts_with('.')))
                .collect();
            files.sort();
            let results: Vec<_> = files
                .par_iter()
                .map(|f| {
                    let stem = f.file_stem().unwrap().to_string_lossy().to_string();
                    let out = out_dir.join(format!("{stem}.qvp"));
                    let ix = words_index_dir.join(format!("{stem}.json"));
                    let page = one(f, &out, Some(&ix), hands.as_ref()).and_then(|d| match d.page.riwayah.is_empty() {
                        // a page that does not say its riwayah would be taken for Hafs
                        true => Err(format!("{}: no edition, so the page has no riwayah", ix.display())),
                        false => Ok(d),
                    });
                    (stem.clone(), page)
                })
                .collect();
            let (mut svg_total, mut qvp_total, mut n, mut errs, mut warns) = (0usize, 0usize, 0usize, 0usize, 0usize);
            let (mut min, mut max) = (usize::MAX, 0usize);
            let mut atlas = qvp_convert::atlas::Builder::default();
            let mut surah_names = qvp_convert::surah_names::Builder::default();
            // the border of a dressed page stands on the blanks every page of the mushaf leaves,
            // so they are known only now that the pages are converted
            let mut results = results;
            let pages = results.iter().filter_map(|(_, r)| r.as_ref().ok()).map(|d| &d.page);
            if let Some((top, bottom)) = qvp_convert::frame::blanks(pages) {
                for (stem, r) in &mut results {
                    let Ok(d) = r else { continue };
                    (d.page.header.blank_top, d.page.header.blank_bottom) = (top, bottom);
                    let bytes = qvp_format::encode(&d.page);
                    fs::write(out_dir.join(format!("{stem}.qvp")), &bytes).expect("write qvp");
                    d.qvp_len = bytes.len();
                }
                println!("blank of every page: {top} above, {bottom} below (quant units)");
            }
            for (stem, r) in results {
                match r {
                    Ok(d) => {
                        n += 1;
                        svg_total += d.svg_len;
                        qvp_total += d.qvp_len;
                        min = min.min(d.qvp_len);
                        max = max.max(d.qvp_len);
                        for x in d.warnings {
                            warns += 1;
                            eprintln!("warn: page {stem}: {x}");
                        }
                        atlas.add_page(&d.page);
                        if let Err(e) = surah_names.add_page(&d.page) {
                            errs += 1;
                            eprintln!("error: page {stem}: {e}");
                        }
                    }
                    Err(e) => {
                        errs += 1;
                        eprintln!("error: {e}");
                    }
                }
            }
            let atlas = atlas.build();
            fs::write(out_dir.join("atlas.qva"), atlas.encode()).expect("write atlas");
            fs::write(out_dir.join("atlas.json"), atlas.to_json()).expect("write atlas json");
            println!(
                "atlas: {} pages, {} surahs, {} rubu_al_hizb boundaries → atlas.qva / atlas.json",
                atlas.pages.len(),
                atlas.surahs.len(),
                atlas.rubu_al_hizbs.len()
            );
            match surah_names.write(&out_dir) {
                Ok(count) => println!("surah names: {count} → {}/{{qvp,svg,font}}", surah_names::DIR),
                Err(e) => {
                    errs += 1;
                    eprintln!("error: {e}");
                }
            }
            println!(
                "pages={n} errors={errs} warnings={warns}\nsvg total {:.1} MB → qvp total {:.2} MB ({:.1}x)\nper page: min {} B, avg {} B, max {} B",
                svg_total as f64 / 1e6,
                qvp_total as f64 / 1e6,
                svg_total as f64 / qvp_total.max(1) as f64,
                min,
                qvp_total / n.max(1),
                max
            );
            if errs != 0 {
                std::process::exit(1);
            }
        }
        // the letter layer of each page: convert the words page in memory, then map the
        // letters page onto it. A page with an error has no file in <out_dir> afterwards.
        "letters" => {
            expect_args(&args, 3, 5);
            let letters_svg = PathBuf::from(&args[2]);
            let words_svg = PathBuf::from(&args[3]);
            let out_dir = PathBuf::from(&args[4]);
            // the words index as `batch` finds it, unless the argument names one
            let words_index = args
                .get(5)
                .map(PathBuf::from)
                .unwrap_or_else(|| words_svg.parent().unwrap_or(Path::new("")).join("index").join("by-page"));
            let letters_index =
                args.get(6).map(PathBuf::from).unwrap_or_else(|| letters_svg.join("index").join("by-page"));
            for (what, d) in [("words", &words_index), ("letters", &letters_index)] {
                if !d.is_dir() {
                    eprintln!("error: no {what} index at {}", d.display());
                    std::process::exit(1);
                }
            }
            println!("words index: {}", words_index.display());
            println!("letters index: {}", letters_index.display());
            let dirs = letter_page::LetterDirs { letters_svg, words_svg, words_index, letters_index };
            let run = letter_page::write_letters(&dirs, &out_dir).unwrap_or_else(|e| {
                eprintln!("error: {e}");
                std::process::exit(1)
            });
            println!("removed {} stale files from {}", run.removed, out_dir.display());
            let (mut n, mut letters, mut pieces, mut bytes, mut warns, mut errs) = (0, 0, 0, 0, 0, 0);
            for (stem, r) in run.pages {
                match r {
                    Ok(w) => {
                        n += 1;
                        letters += w.letters;
                        pieces += w.pieces;
                        bytes += w.bytes;
                        for x in w.warnings {
                            warns += 1;
                            eprintln!("warn: page {stem}: {x}");
                        }
                    }
                    Err(e) => {
                        errs += 1;
                        eprintln!("error: page {stem}: {e}");
                    }
                }
            }
            println!(
                "letters: {n} pages, {letters} letters, {pieces} pieces, {bytes} bytes, {warns} warnings, {errs} errors"
            );
            if errs != 0 {
                std::process::exit(1);
            }
        }
        "ornaments" => {
            if args.len() < 4 {
                usage();
            }
            let dir = PathBuf::from(&args[2]);
            let out = PathBuf::from(&args[3]);
            let mut opts = qvp_convert::ornaments::BuildOptions::default();
            let mut rest = args[4..].iter();
            while let Some(a) = rest.next() {
                match a.as_str() {
                    "--redistributable" => opts.redistributable_only = true,
                    "--opening" => opts.opening = true,
                    "--kind" => match rest.next().and_then(|k| kind_named(k)) {
                        Some(k) => {
                            opts.opening |= k == OrnamentKind::OpeningFrame;
                            opts.kinds.push(k)
                        }
                        None => usage(),
                    },
                    "--style" => match rest.next() {
                        Some(s) => opts.styles.push(s.clone()),
                        None => usage(),
                    },
                    _ => usage(),
                }
            }
            match qvp_convert::ornaments::build(&dir, &opts) {
                Ok((set, report)) => {
                    for w in &report.warnings {
                        eprintln!("warning: {w}");
                    }
                    // a page whose head is not drawn would show none: that set is not built
                    let lacks = qvp_convert::ornaments::missing_heads(&set);
                    if !lacks.is_empty() {
                        for lack in &lacks {
                            eprintln!("error: {lack}");
                        }
                        std::process::exit(1)
                    }
                    let bytes = set.encode();
                    fs::write(&out, &bytes).unwrap_or_else(|e| {
                        eprintln!("error: {}: {e}", out.display());
                        std::process::exit(1)
                    });
                    print!("{}", qvp_convert::ornaments::describe(&set));
                    println!(
                        "{} ornaments, {} outlines, {} bytes -> {}",
                        set.ornaments.len(),
                        set.paths.len(),
                        bytes.len(),
                        out.display()
                    );
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        "ornaments-info" => {
            if args.len() != 3 {
                usage();
            }
            let bytes = fs::read(&args[2]).unwrap_or_else(|e| {
                eprintln!("error: {}: {e}", args[2]);
                std::process::exit(1)
            });
            let set = qvp_format::ornaments::OrnamentSet::decode(&bytes).unwrap_or_else(|e| {
                eprintln!("error: {}: {e:?}", args[2]);
                std::process::exit(1)
            });
            print!("{}", qvp_convert::ornaments::describe(&set));
            let n = set.ornaments.iter().filter(|o| o.license.redistributable).count();
            println!("redistributable: {n} of {}", set.ornaments.len());
        }
        _ => usage(),
    }
}
