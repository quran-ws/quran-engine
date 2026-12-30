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
