// A simple Quran reader over QvpKit, using stock iOS components: NavigationStack + toolbars,
// sheets with Form / List / .searchable, a Menu for memorisation. Tap a word or an ayah mark to highlight it.
import SwiftUI
import UIKit
import QvpKit

@main
struct DemoApp: App {
    var body: some Scene { WindowGroup { ReaderView() } }
}

/// The QvpPageView is owned by the model so actions can relayout / redraw it.
struct PageViewRep: UIViewRepresentable {
    let view: QvpPageView
    func makeUIView(context: Context) -> QvpPageView { view }
    func updateUIView(_ uiView: QvpPageView, context: Context) {}
}

// MARK: - Reader

struct ReaderView: View {
    @StateObject private var m = DemoModel()
    @State private var showGoTo = false
    @State private var showSearch = false
    @State private var showSettings = false
    @State private var showDress = false

    var body: some View {
        reader.onAppear {
            switch UserDefaults.standard.string(forKey: "qvpSheet") {   // screenshots / QA
            case "settings": showSettings = true
            case "search": showSearch = true
            case "goto": showGoTo = true
            case "dress": showDress = true
            default: break
            }
        }
    }

    /// Fill-screen mode is immersive: no bars, the page owns the whole screen, a floating button brings the controls back.
    private var immersive: Bool { m.fillHeight && !m.controlsShown }

    private var reader: some View {
        NavigationStack {
            ZStack(alignment: .bottom) {
                PageViewRep(view: m.view).padding(.bottom, immersive ? 0 : 58).ignoresSafeArea(.keyboard)
                    .overlay(alignment: .top) {
                        if let img = m.flipImage {
                            Image(uiImage: img).resizable().aspectRatio(contentMode: .fit)
                                .offset(x: m.flipOffset).shadow(radius: 8).allowsHitTesting(false)
                        }
                    }
                VStack(spacing: 0) {
                    if m.lettersOn && m.letterTarget != 0 { letterBar }
                    if m.revealOn { revealBar }
                }
            }
            .background(m.bgColor.ignoresSafeArea())
            .overlay { if immersive { showControlsButton } }
            .navigationBarTitleDisplayMode(.inline)
            .toolbar(immersive ? .hidden : .visible, for: .navigationBar, .bottomBar)
            .statusBarHidden(immersive)
            .animation(.easeInOut(duration: 0.2), value: immersive)
            .toolbar {
                ToolbarItem(placement: .principal) {
                    VStack(spacing: 0) {
                        Text(m.title).font(.headline)
                        Text(m.subtitle).font(.caption).foregroundStyle(.secondary)
                    }
                    .accessibilityIdentifier("pageTitle")
                }
                // one button on this side: with two, iOS 26 has no room left for the title and drops it
                ToolbarItem(placement: .topBarLeading) {
                    Button { showGoTo = true } label: { Label("Go to", systemImage: "list.bullet") }
                }
                ToolbarItemGroup(placement: .topBarTrailing) {
                    Button { showSearch = true } label: { Label("Search", systemImage: "magnifyingglass") }
                    Button { showDress = true } label: { Label("Dress", systemImage: "seal") }
                    Button { showSettings = true } label: { Label("Settings", systemImage: "textformat.size") }
                }
                ToolbarItemGroup(placement: .bottomBar) {
                    Button { m.flip(-1) } label: { Label("Previous page", systemImage: "chevron.left") }
                    Spacer()
                    Button { m.playing.toggle() } label: { Label(m.playing ? "Stop following" : "Follow words", systemImage: m.playing ? "pause.fill" : "play.fill") }
                    Spacer()
                    memoriseMenu
                    Spacer()
                    if m.fillHeight {
                        Button { withAnimation { m.controlsShown = false } } label: { Label("Hide controls", systemImage: "arrow.up.left.and.arrow.down.right") }
                        Spacer()
                    }
                    Button { m.flip(+1) } label: { Label("Next page", systemImage: "chevron.right") }
                }
            }
        }
        .tint(m.theme == "sepia" ? .brown : .accentColor)
        .preferredColorScheme(m.theme == "dark" ? .dark : .light)
        .overlay(alignment: .top) {
            if let t = m.toast {
                Text(t).font(.footnote).lineLimit(3).padding(10)
                    .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 10))
                    .padding(.top, 8).padding(.horizontal).transition(.move(edge: .top).combined(with: .opacity))
            }
        }
        .animation(.easeInOut, value: m.toast)
        .sheet(isPresented: $showGoTo) { GoToSheet(m: m) }
        .sheet(isPresented: $showSearch) { SearchSheet(m: m) }
        .sheet(isPresented: $showSettings) { SettingsSheet(m: m) }
        .sheet(isPresented: $showDress) { DressSheet(m: m) }
    }

    /// Floating, translucent: the only chrome left while the page fills the screen. It stands beside
    /// the camera cut-out where a phone has one, and in the bottom corner on every other screen. A
    /// label of the page stands in neither place.
    private var showControlsButton: some View {
        GeometryReader { g in
            let cutOut = g.safeAreaInsets.top >= 48
            Button { withAnimation { m.controlsShown = true } } label: {
                Image(systemName: "chevron.down")
                    .font(.body.weight(.semibold))
                    .frame(width: 40, height: 40)
                    .background(.regularMaterial, in: Circle())
                    .shadow(color: .black.opacity(0.15), radius: 4, y: 1)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Show controls")
            .padding(.trailing, 16)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: cutOut ? .topTrailing : .bottomTrailing)
            .offset(y: cutOut ? -46 : 0)
        }
        .transition(.opacity)
    }

    private var memoriseMenu: some View {
        Menu {
            Section("Mask the current ayah") {
                Button { m.maskModeIdx = 0; m.maskAyah() } label: { Label("Hide words", systemImage: "eye.slash") }
                Button { m.maskModeIdx = 1; m.maskAyah() } label: { Label("Cover words", systemImage: "rectangle.fill") }
            }
            Button { m.unmaskNext() } label: { Label("Reveal next word", systemImage: "arrow.right.circle") }
            Button { m.maskBack() } label: { Label("Hide last revealed", systemImage: "arrow.left.circle") }
            Button { m.removeMask() } label: { Label("Show everything", systemImage: "eye") }
            Divider()
            Toggle(isOn: $m.revealOn) { Label("Greyed page", systemImage: "circle.lefthalf.filled") }
        } label: { Label("Memorise", systemImage: m.revealOn ? "brain.head.profile.fill" : "brain.head.profile") }
    }

    /// The last letter hit, over the page while a tap takes a letter or a mark.
    private var letterBar: some View {
        Text(m.letterInfo.isEmpty ? "Tap a letter or a mark." : m.letterInfo)
            .font(.caption.monospacedDigit()).lineLimit(2)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal).padding(.vertical, 10)
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 14))
            .padding(.horizontal).padding(.bottom, 8)
            .allowsHitTesting(false)
            .accessibilityIdentifier("letterBar")
    }

    private var revealBar: some View {
        HStack {
            Image(systemName: "circle.lefthalf.filled").foregroundStyle(.secondary)
            Slider(value: $m.revealPos, in: 0...max(m.revealMax, 1), step: 1).disabled(m.revealMax < 1)
            Text(m.revealVal).font(.caption.monospacedDigit()).foregroundStyle(.secondary).frame(minWidth: 44, alignment: .trailing)
        }
        .padding(.horizontal).padding(.vertical, 10)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 14))
        .padding(.horizontal).padding(.bottom, 8)
    }
}

// MARK: - Go to

struct GoToSheet: View {
    @ObservedObject var m: DemoModel
    @Environment(\.dismiss) private var dismiss
    @State private var ayahKey = ""
    @State private var query = ""
    private var surahs: [QvpAtlasSurah] { m.atlas?.surahs() ?? [] }
    private var filtered: [QvpAtlasSurah] {
        query.isEmpty ? surahs : (m.atlas?.searchSurahs(query) ?? [])
    }

    // The sections are separate properties because one expression for the whole list
    // exceeds what the Swift type checker will finish.
    @ViewBuilder private var ayahSection: some View {
        Section {
            HStack {
                TextField("Ayah, e.g. 2:255", text: $ayahKey)
                    .keyboardType(.numbersAndPunctuation)
                    .submitLabel(.go)
                    .onSubmit(goAyah)
                Button("Go", action: goAyah).disabled(ayahKey.isEmpty)
            }
        } footer: {
            Text("The whole mushaf is bundled — 604 pages. Type an ayah key, pick a juz, or search a surah by name or number.")
        }
    }

    @ViewBuilder private var juzSection: some View {
        Section("Juz") {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    ForEach(1...30, id: \.self) { j in
                        Button("\(j)") { goJuz(j) }
                            .buttonStyle(.bordered)
                            .controlSize(.small)
                    }
                }
            }
        }
    }

    @ViewBuilder private func surahRow(_ s: QvpAtlasSurah) -> some View {
        let number = Text("\(s.number)")
            .font(.caption.monospacedDigit())
            .foregroundStyle(.secondary)
        let detail = Text("\(s.english) · \(s.ayahCount) ayahs · page \(s.page)")
            .font(.caption)
            .foregroundStyle(.secondary)
        Button {
            m.loadPage(s.page)
            dismiss()
        } label: {
            HStack {
                number.frame(width: 30, alignment: .trailing)
                VStack(alignment: .leading) {
                    Text(s.latin).font(.body)
                    detail
                }
                Spacer()
                Text(s.arabic).font(.title3)
            }
        }
        .tint(.primary)
    }

    @ViewBuilder private var surahSection: some View {
        Section("Surahs") {
            ForEach(filtered, id: \.number) { s in surahRow(s) }
        }
    }

    private func goJuz(_ j: Int) {
        guard let d = m.atlas?.juz(j) else { return }
        m.loadPage(d.page)
        dismiss()
    }

    var body: some View {
        NavigationStack {
            List {
                ayahSection
                juzSection
                surahSection
            }
            .searchable(text: $query, prompt: "Surah name or number")
            .navigationTitle("Go to")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
        .presentationDetents([.medium, .large])
    }
    private func goAyah() { m.gotoField = ayahKey; m.goto(); dismiss() }
}

// MARK: - Search

struct SearchSheet: View {
    @ObservedObject var m: DemoModel
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Group {
                if m.searchField.isEmpty {
                    ContentUnavailableView("Search this page", systemImage: "magnifyingglass", description: Text("Type a word; the engine normalises tashkil and hamzah forms (الرحمان finds الرحمن)."))
                } else if m.searchedEmpty {
                    ContentUnavailableView.search(text: m.searchField)
                } else {
                    List(m.results, id: \.word) { r in
                        Button { m.selectWord(r.word); dismiss() } label: {
                            HStack {
                                Text(r.wordKey).font(.caption.monospacedDigit()).foregroundStyle(.secondary)
                                if r.isLooseMatch { Text("≈").foregroundStyle(.secondary) }
                                Spacer()
                                Text(m.page?.wordTextStandard(r.word) ?? "").font(.title3)
                            }
                        }.tint(.primary)
                    }
                }
            }
            .searchable(text: $m.searchField, placement: .navigationBarDrawer(displayMode: .always), prompt: "الله · الرحمان")
            .navigationTitle("Search")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
        .presentationDetents([.medium, .large])
    }
}

// MARK: - Settings

struct SettingsSheet: View {
    @ObservedObject var m: DemoModel
    @Environment(\.dismiss) private var dismiss

    /// Colour single letters and marks: docs/EXAMPLE-APP.md, feature 12. A separate property,
    /// so the type checker does not see the whole form as one expression.
    @ViewBuilder private var lettersSection: some View {
        Section("Letters") {
            Picker("Tap", selection: $m.letterTarget) { Text("Word").tag(0); Text("Letter").tag(1); Text("Mark").tag(2) }
                .pickerStyle(.segmented).disabled(!m.lettersOn)
            Picker("Colour", selection: $m.letterColorIdx) { Text("Red").tag(0); Text("Blue").tag(1); Text("Green").tag(2); Text("Orange").tag(3) }
                .pickerStyle(.segmented).disabled(!m.lettersOn)
            Toggle("Every match on the page", isOn: $m.letterEveryMatch).disabled(!m.lettersOn)
            Button("Clear letters") { m.clearLetters() }.disabled(!m.lettersOn)
            Text(m.letterInfo.isEmpty ? "Pick letter or mark, then tap the page." : m.letterInfo)
                .font(.caption).foregroundStyle(.secondary).accessibilityIdentifier("letterInfo")
        }
    }

    /// A printed tajweed mushaf's colours (dar-al-maarifa.qtd, when sync-pages.sh bundled it).
    /// Each legend entry turns its classes on and off. A long press on a letter names its class.
    @ViewBuilder private var tajweedSection: some View {
        Section {
            Toggle("Tajweed", isOn: $m.tajweedOn).disabled(m.tajweedScheme == nil).accessibilityIdentifier("tajweedToggle")
            if m.tajweedScheme == nil {
                Text("No scheme in the app: sync-pages.sh copies dist/tajweed/dar-al-maarifa.qtd when it is there.")
                    .font(.caption).foregroundStyle(.secondary)
            } else if m.tajweedOn {
                if !m.lettersOn { Text(DemoModel.noLetterLayer).font(.caption).foregroundStyle(.secondary) }
                ForEach(Array(m.tajweedLegend.enumerated()), id: \.offset) { i, e in
                    Toggle(isOn: legendOn(i)) {
                        HStack(spacing: 10) {
                            Circle().fill(Color(rgba: e.color)).frame(width: 14, height: 14)
                            Text(DemoModel.bilingual(e.label)).font(.callout)
                        }
                    }
                }
            }
        } header: {
            Text(m.tajweedScheme.map { DemoModel.bilingual($0.header.name) } ?? "Tajweed")
        } footer: {
            if m.tajweedScheme != nil { Text("Long-press a letter to see its tajweed rule.") }
        }
    }
    private func legendOn(_ i: Int) -> Binding<Bool> {
        Binding(get: { i < m.tajweedLegendOn.count && m.tajweedLegendOn[i] },
                set: { v in if i < m.tajweedLegendOn.count { m.tajweedLegendOn[i] = v } })
    }

    var body: some View {
        NavigationStack {
            Form {
                Section("Appearance") {
                    Picker("Theme", selection: $m.theme) { Text("Light").tag("light"); Text("Sepia").tag("sepia"); Text("Dark").tag("dark") }.pickerStyle(.segmented)
                    Toggle("Coloured marks", isOn: $m.markColours)
                    Toggle("Hide tashkil", isOn: $m.hideMarks)
                    Toggle("Gold ayah marks", isOn: $m.goldAyahMarks)
                }
                tajweedSection
                Section("Pinch") {
                    Picker("Pinch", selection: $m.zoomModeIdx) { Text("Steps").tag(0); Text("Free").tag(1); Text("Magnify").tag(2) }.pickerStyle(.segmented)
                    Text(m.zoomModeIdx == 2
                         ? "Magnify scales the printed page: the rows stay where the print has them and the reader pans."
                         : "The page keeps the screen's width and the ink grows: fewer words fit a row, the rest move down, and the page scrolls. Steps land on the sizes this page breaks best at; Free takes whatever the fingers ask for.")
                        .font(.caption).foregroundStyle(.secondary)
                    if m.zoomModeIdx != 2 {
                        Picker("Size", selection: $m.zoomStep) {
                            Text("printed").tag(0)
                            ForEach(Array(m.zoomSteps.enumerated()), id: \.offset) { i, z in
                                Text(String(format: "×%.2f", z)).tag(i + 1)
                            }
                        }.pickerStyle(.segmented)
                    }
                }
                Section("Layout") {
                    Toggle("Fill screen height", isOn: $m.fillHeight)
                    LabeledContent("Line spacing") { Text(String(format: "×%.2f", m.lineSpacing / 100)).monospacedDigit() }
                    Slider(value: $m.lineSpacing, in: 100...220, step: 5) { Text("Line spacing") }
                    LabeledContent("Top padding") { Text("\(Int(m.padTop)) pt").monospacedDigit() }
                    Slider(value: $m.padTop, in: 0...120, step: 4) { Text("Top padding") }
                    LabeledContent("Bottom padding") { Text("\(Int(m.padBottom)) pt").monospacedDigit() }
                    Slider(value: $m.padBottom, in: 0...120, step: 4) { Text("Bottom padding") }
                    Button("Add leading to fill the screen") { m.leadingToFill() }
                    Text("Leading only grows — the printed lineSpacing is the floor, so the lines never close up — and the text width is always the screen's.")
                        .font(.caption).foregroundStyle(.secondary)
                }
                Section("Highlights") {
                    Picker("Style", selection: $m.hlModeIdx) { Text("Band + ink").tag(0); Text("Band").tag(1); Text("Ink").tag(2) }
                    LabeledContent("Fade") { Text("\(Int(m.hlMs)) ms").monospacedDigit() }
                    Slider(value: $m.hlMs, in: 0...800, step: 50) { Text("Fade") }
                }
                Section("This page") { Text(m.meta).font(.caption).foregroundStyle(.secondary) }
                lettersSection
                Section("Engine") {
                    Text(m.hudText).font(.caption.monospaced()).foregroundStyle(.secondary).accessibilityIdentifier("engineStats")
                }
                Section { Button("Reset styles, highlights and masks", role: .destructive) { m.clearAll() } }
            }
            .navigationTitle("Reading")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
    }
}

// MARK: - Dress

/// Another mushaf's ornaments on the page, a preset or one ornament per kind to mix, and the
/// labels around it. The engine places everything; this sheet only says which, and shows the
/// engine's readout.
struct DressSheet: View {
    @ObservedObject var m: DemoModel
    @Environment(\.dismiss) private var dismiss

    private func kindPicker(_ title: String, _ kind: OrnamentKind, _ selection: Binding<Int>, none: String) -> some View {
        Picker(title, selection: selection) {
            Text(none).tag(-1)
            ForEach(m.ornaments?.ofKind(kind) ?? [], id: \.index) { o in
                Text(o.riwayah.isEmpty ? o.style : "\(o.style), \(o.riwayah)").tag(o.index)
            }
        }
    }
    private func label(_ l: DressLabel) -> Binding<Bool> {
        Binding(get: { m.dressLabels.contains(l) },
                set: { on in if on { m.dressLabels.insert(l) } else { m.dressLabels.remove(l) } })
    }
    private func lineArt(_ kind: OrnamentKind) -> Binding<Bool> {
        Binding(get: { m.dressLineArt.contains(kind) },
                set: { on in if on { m.dressLineArt.insert(kind) } else { m.dressLineArt.remove(kind) } })
    }
    private func colour(_ o: Ornament, _ part: OrnamentPart) -> Binding<Color> {
        Binding(get: { Color(cgColor: QvpColor.cgColor(m.dressColor(o, part))) },
                set: { c in m.setDressColor(o, part, QvpColor.rgba(UIColor(c).cgColor)) })
    }

    @ViewBuilder private var chooseSection: some View {
        Section {
            Picker("Mushaf", selection: Binding(get: { m.dressStyle }, set: { m.dressStyle = $0 })) {
                Text("As printed").tag("")
                ForEach(m.dressPresets, id: \.style) { s in Text(s.riwayah.isEmpty ? s.style : "\(s.style), \(s.riwayah)").tag(s.style) }
                if m.dressStyle == "mixed" { Text("Mixed").tag("mixed") }
            }
            kindPicker("Medallion", .ayahMark, $m.dressAyahMark, none: "As printed")
            kindPicker("Band", .surahHeader, $m.dressSurahHeader, none: "As printed")
            kindPicker("Border", .pageFrame, $m.dressPageFrame, none: "None")
            kindPicker("Margin frame", .marginFrame, $m.dressMarginFrame, none: "Plain medallion")
        } footer: {
            Text(m.ornaments == nil ? "No ornaments.qvo beside the pages." : "A mushaf takes its medallion, band, border and margin frame together. Pick a kind on its own to mix. The margin frame goes around the margin marks.")
        }
        .disabled(m.ornaments == nil)
        Section {
            Toggle("Surah name", isOn: label(.surahName))
            Toggle("Surah number", isOn: label(.surahNumber))
            Toggle("Juz", isOn: label(.juz))
            Toggle("Page number", isOn: label(.pageNumber))
            Toggle("Margin marks", isOn: label(.marginMark))
            kindPicker("Lettering", .lettering, $m.dressLettering, none: "The border's own")
        } header: {
            Text("Labels")
        } footer: {
            Text("The first two pages carry no labels, as in the prints.")
        }
        .disabled(m.ornaments == nil)
    }

    @ViewBuilder private var shapeSection: some View {
        Section("Line art") {
            Toggle("Medallion", isOn: lineArt(.ayahMark))
            Toggle("Band", isOn: lineArt(.surahHeader))
            Toggle("Border", isOn: lineArt(.pageFrame))
            Toggle("Margin frame", isOn: lineArt(.marginFrame))
        }
        Section("Size and spacing") {
            LabeledContent("Breathing space") { Text("\(Int(m.dressGap))").monospacedDigit() }
            Slider(value: $m.dressGap, in: 0...30, step: 1) { Text("Breathing space") }
            LabeledContent("Band inset") { Text("\(Int(m.dressBandGap))").monospacedDigit() }
            Slider(value: $m.dressBandGap, in: 0...24, step: 1) { Text("Band inset") }
            LabeledContent("Medallion size") { Text(String(format: "×%.2f", m.dressMarkScaleShown) + (m.dressMarkScale > 0 ? "" : " (design)")).monospacedDigit() }
            Slider(value: Binding(get: { m.dressMarkScaleShown }, set: { m.dressMarkScale = $0 }), in: 0.5...2.5, step: 0.05) { Text("Medallion size") }
            // the lowest stop of the slider leaves the border's size to the engine
            LabeledContent("Border size") { Text(m.dressFrameScale > 0 ? String(format: "×%.2f", m.dressFrameScale) : "auto").monospacedDigit() }
            Slider(value: Binding(get: { max(m.dressFrameScale, 0.45) }, set: { m.dressFrameScale = $0 > 0.46 ? $0 : 0 }), in: 0.45...2, step: 0.05) { Text("Border size") }
            LabeledContent("Label size") { Text(String(format: "×%.2f", m.dressLabelScale)).monospacedDigit() }
            Slider(value: $m.dressLabelScale, in: 0.6...2, step: 0.05) { Text("Label size") }
        }
    }

    @ViewBuilder private var coloursSection: some View {
        let chosen = m.dressChosen
        if !chosen.isEmpty {
            Section("Colours") {
                ForEach(chosen, id: \.index) { o in
                    ForEach(m.dressParts(o), id: \.index) { part in
                        ColorPicker("\(o.kind.name.replacingOccurrences(of: "_", with: " ")) \(part.name)", selection: colour(o, part))
                    }
                }
            }
        }
    }

    var body: some View {
        NavigationStack {
            Form {
                chooseSection
                shapeSection
                coloursSection
                Section {
                    Button("As printed") { m.undress() }
                    Text(m.dressReadout).font(.caption).foregroundStyle(.secondary).accessibilityIdentifier("dressReadout")
                }
            }
            .navigationTitle("Dress")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
        }
        .presentationDetents([.medium, .large])
    }
}

extension Color {
    /// A "#rrggbb" colour, as a tajweed scheme's header gives it. Grey for anything else.
    /// 0xRRGGBBAA, as the engine gives a colour.
    init(rgba: UInt32) {
        self.init(red: Double(rgba >> 24 & 0xff) / 255, green: Double(rgba >> 16 & 0xff) / 255, blue: Double(rgba >> 8 & 0xff) / 255, opacity: Double(rgba & 0xff) / 255)
    }
    init(hex: String) {
        let v = UInt32(hex.trimmingCharacters(in: CharacterSet(charactersIn: "#")), radix: 16) ?? 0x808080
        self.init(red: Double(v >> 16 & 0xff) / 255, green: Double(v >> 8 & 0xff) / 255, blue: Double(v & 0xff) / 255)
    }
}
