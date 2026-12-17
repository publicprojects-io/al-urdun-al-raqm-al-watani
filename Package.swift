// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "al-urdun-al-raqm-al-watani-with-swift",
    platforms: [.macOS(.v10_15), .iOS(.v13), .tvOS(.v13), .watchOS(.v6)],
    products: [
        .library(name: "PublicProjectsAlUrdunAlRaqmAlWatani", targets: ["PublicProjectsAlUrdunAlRaqmAlWatani"]),
    ],
    targets: [
        .target(name: "PublicProjectsAlUrdunAlRaqmAlWatani", path: "implementations/swift/Sources/PublicProjectsAlUrdunAlRaqmAlWatani"),
        .testTarget(name: "PublicProjectsAlUrdunAlRaqmAlWataniTests", dependencies: ["PublicProjectsAlUrdunAlRaqmAlWatani"], path: "implementations/swift/Tests/PublicProjectsAlUrdunAlRaqmAlWataniTests"),
    ]
)
