import Foundation

// ── Rust FFI declarations ─────────────────────────────────────────────────────

@_silgen_name("crepus_mobile_dispatch_and_store_nul")
private func crepusMobileDispatchAndStoreNul(_ action: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>?
@_silgen_name("crepus_mobile_dispatch_change_and_store_nul")
private func crepusMobileDispatchChangeAndStoreNul(_ action: UnsafePointer<CChar>, _ bind: UnsafePointer<CChar>, _ value: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>?
@_silgen_name("crepus_mobile_free_string")
private func crepusMobileFreeString(_ pointer: UnsafeMutablePointer<CChar>?)

// ── Action bridge ─────────────────────────────────────────────────────────────

private let actionQueue = DispatchQueue(label: "dev.crepuscularity.mobile-app.actions", qos: .userInitiated)

@MainActor
public enum CrepusRustActions {
    /// Wire `CrepusActions.dispatch` to the Rust FFI and apply results.
    public static func install() {
        CrepusActions.dispatch = { action in
            actionQueue.sync {
                dispatchStored(action)
            }
        }
        CrepusActions.resultSink = { result in
            CrepusActions.applyResult(result)
        }
    }

    /// Dispatch an action string to Rust and return the JSON result.
    public static func dispatchStored(_ action: String) -> String {
        action.withCString { pointer in
            guard let output = crepusMobileDispatchAndStoreNul(pointer) else {
                return "{}"
            }
            defer { crepusMobileFreeString(output) }
            return String(cString: output)
        }
    }

    /// Dispatch a bind change to Rust and return the JSON result.
    public static func dispatchChangeStored(_ action: String, bind: String, value: Any) -> String {
        guard let valueJson = encodeJsonValue(value) else {
            return "{\"ok\":false,\"error\":\"json encode failure\"}"
        }
        return action.withCString { actionPointer in
            bind.withCString { bindPointer in
                valueJson.withCString { valuePointer in
                    guard let output = crepusMobileDispatchChangeAndStoreNul(actionPointer, bindPointer, valuePointer) else {
                        return "{}"
                    }
                    defer { crepusMobileFreeString(output) }
                    return String(cString: output)
                }
            }
        }
    }

    nonisolated static func encodeJsonValue(_ value: Any) -> String? {
        guard JSONSerialization.isValidJSONObject([value]),
              let data = try? JSONSerialization.data(withJSONObject: value, options: [.fragmentsAllowed])
        else { return nil }
        return String(data: data, encoding: .utf8)
    }
}
