import Foundation
import XCTest
@testable import NativeShell

/// What the result sink saw. The sink is `@Sendable`, so its records live on the main actor.
@MainActor
private final class SinkRecordings {
    var messages: [String] = []
    var actions: [String] = []
    var rejected = false
}

final class QueuedEditsTests: XCTestCase {
    @MainActor
    func testQueuedEditsCommitInOrderWithCapturedValues() throws {
        CrepusRustActions.install()
        let model = CrepusStateStore.shared
        let initialRevision = model.revision
        let first = "first \"quoted\" \\ newline\n雪"
        let final = "final 🦋"
        let expectedMessages = [first, "second", final, final, final, final, final]
        let installedSink = CrepusActions.resultSink
        let recorded = SinkRecordings()
        CrepusActions.resultSink = { raw in
            XCTAssertTrue(Thread.isMainThread)
            installedSink(raw)
            let result = try! JSONSerialization.jsonObject(with: Data(raw.utf8)) as! [String: Any]
            XCTAssertEqual(result["ok"] as? Bool, true, raw)
            // The generated code calls every sink on the main thread.
            MainActor.assumeIsolated {
                recorded.messages.append(model.text("note"))
                recorded.actions.append(result["action"] as! String)
            }
        }
        CrepusActions.performChange(nil, bind: "note", value: first)
        CrepusActions.performChange("sync", bind: "note", value: "second")
        CrepusActions.performChange(nil, bind: "note", value: final)
        CrepusActions.perform("sync")
        CrepusActions.performChange(nil, bind: "enabled", value: true)
        CrepusActions.performChange(nil, bind: "ratio", value: 13.5)
        let payload = NSMutableDictionary(dictionary: ["text": "captured"])
        CrepusActions.performChange(nil, bind: "snapshot", value: payload)
        payload["text"] = "mutated after submission"
        // All submitted edits retain the sink captured before replacement.
        CrepusActions.resultSink = { _ in XCTFail("replacement sink used by queued edit") }
        let deadline = Date().addingTimeInterval(10)
        while recorded.messages.count < expectedMessages.count && Date() < deadline {
            RunLoop.main.run(until: Date().addingTimeInterval(0.005))
        }
        XCTAssertEqual(recorded.messages, expectedMessages)
        XCTAssertEqual(recorded.actions, ["bind", "sync", "bind", "sync", "bind", "bind", "bind"])
        XCTAssertEqual(model.revision, initialRevision + 7)
        XCTAssertEqual(model.text("note"), final)
        XCTAssertTrue(model.bool("enabled"))
        XCTAssertEqual(model.number("ratio"), 13.5)
        XCTAssertEqual(model.text("snapshot.text"), "captured")

        CrepusActions.resultSink = { raw in
            let result = try! JSONSerialization.jsonObject(with: Data(raw.utf8)) as! [String: Any]
            XCTAssertEqual(result["ok"] as? Bool, false)
            MainActor.assumeIsolated { recorded.rejected = true }
        }
        CrepusActions.performChange(nil, bind: "ratio", value: Double.nan)
        XCTAssertTrue(recorded.rejected)
        XCTAssertEqual(model.number("ratio"), 13.5)
        print("PASS fresh Swift host: FIFO edits/ordinary actions, captured sink/value, final text/bool/number, invalid JSON rejection")
    }
}
