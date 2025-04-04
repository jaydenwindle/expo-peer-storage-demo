import { NativeModule, requireNativeModule } from 'expo';

import { ExpoPeerStorageModuleEvents } from './ExpoPeerStorage.types';

declare class ExpoPeerStorageModule extends NativeModule<ExpoPeerStorageModuleEvents> {
  PI: number;
  hello(): string;
  setValueAsync(value: string): Promise<void>;
}

// This call loads the native module object from the JSI.
export default requireNativeModule<ExpoPeerStorageModule>('ExpoPeerStorage');
