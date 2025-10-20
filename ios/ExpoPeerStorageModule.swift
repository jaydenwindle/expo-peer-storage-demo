import ExpoModulesCore

public class ExpoPeerStorageModule: Module {
  // Each module class must implement the definition function. The definition consists of components
  // that describes the module's functionality and behavior.
  // See https://docs.expo.dev/modules/module-api for more details about available components.
  public func definition() -> ModuleDefinition {
    // Sets the name of the module that JavaScript code will use to refer to the module. Takes a string as an argument.
    // Can be inferred from module's class name, but it's recommended to set it explicitly for clarity.
    // The module will be accessible from `requireNativeModule('ExpoPeerStorage')` in JavaScript.
    Name("ExpoPeerStorage")

    // Sets constant properties on the module. Can take a dictionary or a closure that returns a dictionary.
    Constants([
      "PI": Double.pi
    ])

    // Defines event names that the module can send to JavaScript.
    Events("onChange")

    // Defines a JavaScript synchronous function that runs the native code on the JavaScript thread.
    Function("hello") {
      return "Hello world! 👋"
    }

    // Defines a JavaScript function that always returns a Promise and whose native code
    // is by default dispatched on the different thread than the JavaScript runtime runs on.
    AsyncFunction("setValueAsync") { (value: String) in
      print("initializing peer storage client")
      // Create a new PeerStorageClient using the generated convenience initializer.
      let client = PeerStorageClient()
      
      print("initialized peer storage client")

      do {
          // Start the router process. This calls the underlying Rust code via UniFFI.
          try await client.start()
          print("Router started successfully.")
          
          // You can perform any additional tasks here while the router is running.
          let fileURL = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first?.appendingPathComponent("Cargo.toml").absoluteString
          try await client.receive(ticketStr:"blobacqbqoh6t6oybbjmssl6rom6lv23kidwslcf4lqf3xhshoslq46qyaaaad5bfwozhwaylapyrm3q47gdonb255ow5aqslofz5zc4zeerhmwvm", filename: fileURL!)
          print("File received successfully.")
          
          // Stop the router process, gracefully shutting it down.
          // try await client.stop()
          // print("Router stopped successfully.")
      } catch let error as LocalizedError {
          print("Error: \(error.errorDescription ?? "No description available")")
      } catch {
          // Handle any errors thrown during start or stop.
          print("An error occurred: \(error) \(error)")
      }

      // Send an event to JavaScript.
      self.sendEvent("onChange", [
        "value": value
      ])
    }
  }
}
