import { requireNativeView } from 'expo';
import * as React from 'react';

import { ExpoPeerStorageViewProps } from './ExpoPeerStorage.types';

const NativeView: React.ComponentType<ExpoPeerStorageViewProps> =
  requireNativeView('ExpoPeerStorage');

export default function ExpoPeerStorageView(props: ExpoPeerStorageViewProps) {
  return <NativeView {...props} />;
}
