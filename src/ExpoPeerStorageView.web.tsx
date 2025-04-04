import * as React from 'react';

import { ExpoPeerStorageViewProps } from './ExpoPeerStorage.types';

export default function ExpoPeerStorageView(props: ExpoPeerStorageViewProps) {
  return (
    <div>
      <iframe
        style={{ flex: 1 }}
        src={props.url}
        onLoad={() => props.onLoad({ nativeEvent: { url: props.url } })}
      />
    </div>
  );
}
