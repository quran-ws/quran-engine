// The iOS samples. The example app compiles this file.
// snippet:page
import QvpKit
import UIKit

final class PageViewController: UIViewController {
    // where one mushaf's files are
    private let base = URL(string: "https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441")!
    private let pageView = QvpPageView()

    override func loadView() { view = pageView }

    override func viewDidLoad() {
        super.viewDidLoad()
        Task {
            do {
                let (data, _) = try await URLSession.shared.data(from: base.appendingPathComponent("042.qvp"))
                pageView.page = try QvpPage(bytes: data)
            } catch {
                // show the reason: an empty screen tells the reader nothing
                let label = UILabel()
                label.numberOfLines = 0
                label.text = "\(error) \(QvpError.lastReason)"
                view = label
            }
        }
    }
}
// end

extension UIViewController {
    /// A page from the app's own files.
    func showBundledPage() throws {
        // snippet:readme
        let url = Bundle.main.url(forResource: "042", withExtension: "qvp")!
        let pageView = QvpPageView()
        pageView.page = try QvpPage(bytes: Data(contentsOf: url))
        pageView.frame = view.bounds
        view.addSubview(pageView)
        // end
    }
}

// snippet:tajweed
/// Colour `page` by tajweed. `letters` are the bytes of the page's `042.qvl`, and `scheme` those
/// of `<scheme>.qtd` for the same mushaf. Call it before the view gets the page.
func colourTajweed(_ page: QvpPage, letters: Data, scheme: Data) throws {
    page.attachLetters(letters)
    page.styleTajweed(try QvpTajweed(bytes: scheme))
}
// end

// snippet:alone
/// Draws the given paths of a page with nothing else, `box` filling the view's width.
final class AloneView: UIView {
    private let page: QvpPage, paths: [Int], box: CGRect

    init(page: QvpPage, paths: [Int], box: CGRect) {
        (self.page, self.paths, self.box) = (page, paths, box)
        super.init(frame: .zero)
        isOpaque = false
    }
    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override func draw(_ rect: CGRect) {
        guard let ctx = UIGraphicsGetCurrentContext(), box.width > 0 else { return }
        let scale = bounds.width / box.width
        ctx.scaleBy(x: scale, y: scale)
        ctx.translateBy(x: -box.minX, y: -box.minY)
        ctx.setFillColor(UIColor.label.cgColor)
        let all = page.buildPaths()
        for i in paths {
            ctx.addPath(all[i])
            ctx.fillPath(using: page.pathEvenOdd(i) ? .evenOdd : .winding)
        }
    }
}

private extension QvpPage {
    func pathsOfWord(_ w: Int) -> [Int] { Array(words[w].firstPath ..< words[w].firstPath + words[w].nPaths) }
    func boxOfWord(_ w: Int) -> CGRect {
        let b = words[w]
        return CGRect(x: CGFloat(b.x0), y: CGFloat(b.y0), width: CGFloat(b.x1 - b.x0), height: CGFloat(b.y1 - b.y0))
    }
}

func lineAlone(_ page: QvpPage, line: Int) -> UIView {
    let words = page.targetWords(Target.line(line))
    let box = words.reduce(CGRect.null) { $0.union(page.boxOfWord($1)) }
    return AloneView(page: page, paths: words.flatMap { page.pathsOfWord($0) }, box: box)
}

func wordAlone(_ page: QvpPage, word: Int) -> UIView {
    AloneView(page: page, paths: page.pathsOfWord(word), box: page.boxOfWord(word))
}

/// Needs the letter layer: `page.attachLetters(bytes)`.
func letterAlone(_ page: QvpPage, word: Int, letter: Int) -> UIView? {
    guard let l = page.letter(word, letter) else { return nil }
    let box = CGRect(x: CGFloat(l.x0), y: CGFloat(l.y0), width: CGFloat(l.x1 - l.x0), height: CGFloat(l.y1 - l.y0))
    return AloneView(page: page, paths: page.letterMembers(word, letter).map { $0.path }, box: box)
}
// end

func searchPage(_ page: QvpPage) -> [Int] {
    // snippet:search
    // the words of this page that match, in reading order
    let found = page.search("الله")
    let marks = found.map { page.highlight(Target.word($0.word)) }
    // end
    return marks
}

func copyAyah(_ page: QvpPage, first: Int, last: Int) {
    // snippet:copy
    // `first` and `last` are word indices, such as the `word` of a hit
    page.select(first, last)
    UIPasteboard.general.string = page.selectionText(citation: true) // standard Unicode, with the citation
    // end
}

func undressPage(_ page: QvpPage, in view: QvpPageView) {
    // snippet:undress
    page.undress() // the printed ayah marks and bands come back, the labels go
    view.setNeedsDisplay()
    // end
}

func hideSelector(_ page: QvpPage, in view: QvpPageView) {
    // snippet:hide-selector
    let handle = page.hide(Selector.kind(QvpKind.MARK)) // a reading view without vowel marks
    view.setNeedsDisplay()
    // to show them again
    page.removeStyle(handle)
    view.setNeedsDisplay()
    // end
}

func colours(_ page: QvpPage, in view: QvpPageView) {
    // snippet:colours
    view.paperColor = UIColor(red: 0.984, green: 0.961, blue: 0.902, alpha: 1) // the paper
    page.setDefaultColor(0x3b2f1eff) // the ink, 0xRRGGBBAA
    view.setNeedsDisplay()
    // end
}

func highlightAyah(_ page: QvpPage, in view: QvpPageView) {
    // snippet:highlight
    let handle = page.highlight(Target.ayah(2, 255), QvpHighlightStyle(band: 0xd6a3264d, transitionMs: 200))
    page.moveHighlight(handle, Target.ayah(2, 256)) // the band slides to the next ayah
    page.removeHighlight(handle)
    view.setNeedsDisplay()
    // end
}

func passageCard(_ page: QvpPage) throws -> UIImage {
    // snippet:passage
    // 2:255 as a card: the words of the ayah on rows of the card, with its medallion
    page.style(Selector.word(page.findWord(2, 255, 1)), 0xc62828ff) // a colour of your own
    let passage = try QvpPassage(pages: [page], surah: 2, from: 255)
    let layout = passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing, keepAyahMark: true))!
    let size = CGSize(width: CGFloat(layout.width), height: CGFloat(layout.height))
    let card = UIGraphicsImageRenderer(size: size).image { context in
        try? layout.draw(in: context.cgContext, pages: [page.pageNo: page],
                         draws: passage.styledDrawList(pages: [page]), pageColors: true)
    }
    // end
    return card
}

func exportAyah(_ page: QvpPage, card: UIImage) -> (png: Data?, svg: String?) {
    // snippet:export
    let png = card.pngData() // the card as a PNG
    let svg = page.cropSvg(Target.ayah(2, 255)) // one ayah, as an SVG document
    // end
    return (png, svg)
}
