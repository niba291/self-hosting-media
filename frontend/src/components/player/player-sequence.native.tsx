import { forwardRef, useImperativeHandle, useRef } from "react";
import { View } from "react-native";
import PagerView from "react-native-pager-view";
import type {
  PlayerSequenceHandle,
  PlayerSequenceProps,
} from "@/components/player/player-sequence-types";

export const PlayerSequence = forwardRef<PlayerSequenceHandle, PlayerSequenceProps>(
  function PlayerSequence(
    { items, initialIndex, scrollEnabled, onIndexChange, renderPage },
    ref,
  ) {
    const pagerRef = useRef<PagerView>(null);

    useImperativeHandle(
      ref,
      () => ({
        setPage(index, animated = true) {
          if (animated) {
            pagerRef.current?.setPage(index);
          } else {
            pagerRef.current?.setPageWithoutAnimation(index);
          }
        },
      }),
      [],
    );

    return (
      <PagerView
        ref={pagerRef}
        style={{ flex: 1 }}
        initialPage={initialIndex}
        orientation="vertical"
        offscreenPageLimit={1}
        overScrollMode="never"
        scrollEnabled={scrollEnabled}
        onPageSelected={(event) => onIndexChange(event.nativeEvent.position)}
      >
        {items.map((item, index) => (
          <View key={item.id} collapsable={false} style={{ flex: 1 }}>
            {renderPage(index)}
          </View>
        ))}
      </PagerView>
    );
  },
);
