import AVFoundation
import Foundation

enum OggOpusError: Error {
  case notOpus
  case malformed
  case converter
}

/// AVFoundation decodes Opus but cannot open the Ogg container Matrix voice messages use.
enum OggOpusConverter {
  static func convertToM4a(src: URL, dest: URL) throws {
    let packets = try OggPacketReader(data: try Data(contentsOf: src)).packets()
    guard packets.count > 2, packets[0].starts(with: Array("OpusHead".utf8)) else {
      throw OggOpusError.notOpus
    }
    let head = packets[0]
    guard head.count >= 19 else { throw OggOpusError.malformed }
    let channels = AVAudioChannelCount(head[9])
    let preSkip = Int(head[10]) | Int(head[11]) << 8
    let audioPackets = packets.dropFirst(2)

    var description = AudioStreamBasicDescription(
      mSampleRate: 48_000,
      mFormatID: kAudioFormatOpus,
      mFormatFlags: 0,
      mBytesPerPacket: 0,
      mFramesPerPacket: UInt32(samplesPerPacket(audioPackets.first ?? Data())),
      mBytesPerFrame: 0,
      mChannelsPerFrame: channels,
      mBitsPerChannel: 0,
      mReserved: 0
    )
    guard
      let opusFormat = AVAudioFormat(streamDescription: &description),
      let pcmFormat = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: 48_000, channels: channels, interleaved: false),
      let converter = AVAudioConverter(from: opusFormat, to: pcmFormat)
    else { throw OggOpusError.converter }

    let settings: [String: Any] = [
      AVFormatIDKey: kAudioFormatMPEG4AAC,
      AVSampleRateKey: 48_000,
      AVNumberOfChannelsKey: channels,
      AVEncoderBitRateKey: 64_000 * Int(channels),
    ]
    let output = try AVAudioFile(forWriting: dest, settings: settings, commonFormat: .pcmFormatFloat32, interleaved: false)

    var remaining = audioPackets.makeIterator()
    var skip = preSkip
    while true {
      guard let pcm = AVAudioPCMBuffer(pcmFormat: pcmFormat, frameCapacity: 5760) else { throw OggOpusError.converter }
      var error: NSError?
      var finished = false
      let status = converter.convert(to: pcm, error: &error) { _, inputStatus in
        guard let packet = remaining.next() else {
          finished = true
          inputStatus.pointee = .endOfStream
          return nil
        }
        let buffer = AVAudioCompressedBuffer(format: opusFormat, packetCapacity: 1, maximumPacketSize: packet.count)
        packet.withUnsafeBytes { bytes in
          buffer.data.copyMemory(from: bytes.baseAddress!, byteCount: packet.count)
        }
        buffer.packetDescriptions?.pointee = AudioStreamPacketDescription(
          mStartOffset: 0, mVariableFramesInPacket: 0, mDataByteSize: UInt32(packet.count))
        buffer.packetCount = 1
        buffer.byteLength = UInt32(packet.count)
        inputStatus.pointee = .haveData
        return buffer
      }
      if status == .error { throw error ?? OggOpusError.converter }
      if pcm.frameLength > 0 {
        let drop = min(skip, Int(pcm.frameLength))
        skip -= drop
        if drop < Int(pcm.frameLength) {
          if drop > 0, let channelData = pcm.floatChannelData {
            for channel in 0..<Int(channels) {
              let samples = channelData[channel]
              samples.update(from: samples + drop, count: Int(pcm.frameLength) - drop)
            }
            pcm.frameLength -= AVAudioFrameCount(drop)
          }
          try output.write(from: pcm)
        }
      }
      if finished || status == .endOfStream { break }
    }
  }
}

/// RFC 6716 section 3.1: the TOC byte gives the frame duration and the frame count.
private func samplesPerPacket(_ packet: Data) -> Int {
  guard let toc = packet.first else { return 960 }
  let config = Int(toc >> 3)
  let frameSamples: Int
  switch config {
  case 0...11: frameSamples = [480, 960, 1920, 2880][config % 4]
  case 12...15: frameSamples = [480, 960][config % 2]
  default: frameSamples = [120, 240, 480, 960][config % 4]
  }
  let frames: Int
  switch toc & 0x03 {
  case 0: frames = 1
  case 3: frames = packet.count > 1 ? Int(packet[packet.startIndex + 1] & 0x3F) : 1
  default: frames = 2
  }
  return frameSamples * max(frames, 1)
}

struct OggPacketReader {
  let data: Data

  func packets() throws -> [Data] {
    var packets: [Data] = []
    var pending = Data()
    var offset = data.startIndex
    while offset + 27 <= data.endIndex {
      guard data[offset..<offset + 4].elementsEqual("OggS".utf8) else { throw OggOpusError.malformed }
      let segmentCount = Int(data[offset + 26])
      let tableStart = offset + 27
      guard tableStart + segmentCount <= data.endIndex else { throw OggOpusError.malformed }
      var bodyOffset = tableStart + segmentCount
      for index in 0..<segmentCount {
        let length = Int(data[tableStart + index])
        guard bodyOffset + length <= data.endIndex else { throw OggOpusError.malformed }
        pending.append(data[bodyOffset..<bodyOffset + length])
        bodyOffset += length
        if length < 255 {
          packets.append(pending)
          pending = Data()
        }
      }
      offset = bodyOffset
    }
    return packets
  }
}
