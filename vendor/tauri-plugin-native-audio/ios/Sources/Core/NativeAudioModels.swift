import Foundation

let nativeAudioStateEvent = "native_audio_state"

struct NativeAudioState: Encodable, Sendable {
  let status: String
  let currentTime: Double
  let duration: Double
  let isPlaying: Bool
  let buffering: Bool
  let rate: Double
  let error: String?
}

struct SetSourceArgs: Decodable, Sendable {
  let src: String
  let title: String?
  let artist: String?
  let artworkUrl: String?
}

struct SeekToArgs: Decodable, Sendable {
  let position: Double?
}

struct SetRateArgs: Decodable, Sendable {
  let rate: Double?
}

enum NativeAudioRuntimeError: LocalizedError {
  case invalidSource
  case invalidRate

  var errorDescription: String? {
    switch self {
    case .invalidSource:
      return "invalid source"
    case .invalidRate:
      return "rate must be > 0"
    }
  }
}

struct PlaybackMetadata: Sendable {
  let title: String?
  let artist: String?
  let artworkURL: String?
}

struct RuntimeSnapshot: Sendable {
  let sourceRevision: Int64
  let seekRevision: Int64
  let state: NativeAudioState
}
