import { registerWebModule, NativeModule } from 'expo';

import { ExpoPeerStorageModuleEvents } from './ExpoPeerStorage.types';

class ExpoPeerStorageModule extends NativeModule<ExpoPeerStorageModuleEvents> {
  PI = Math.PI;
  async setValueAsync(value: string): Promise<void> {
    this.emit('onChange', { value });
  }
  hello() {
    return 'Hello world! 👋';
  }
}

export default registerWebModule(ExpoPeerStorageModule);
