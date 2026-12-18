import { forwardRef, useImperativeHandle, useRef, useState } from "react";
import { FlatList, useWindowDimensions, View, type LayoutChangeEvent } from "react-native";
import type {
  PlayerSequenceHandle,
  PlayerSequenceItem,
  PlayerSequenceProps,
} from "@/components/player/player-sequence-types";

export const PlayerSequence = forwardRef<PlayerSequenceHandle, PlayerSequenceProps>(
  function PlayerSequence(
    { items, initialIndex, scrollEnabled, onIndexChange, renderPage },
    ref,
  ) {
    const { height: windowHeight } = useWindowDimensions();
    const [pageHeight, setPageHeight] = useState(windowHeight);
    const listRef = useRef<FlatList<PlayerSequenceItem>>(null);

    useImperativeHandle(
      ref,
      () => ({
        setPage(index, animated = true) {
          listRef.current?.scrollToIndex({ index, animated });
        },
      }),
      [],
    );

    const handleLayout = (event: LayoutChangeEvent) => {
      const height = event.nativeEvent.layout.height;
      if (height > 0 && Math.abs(height - pageHeight) > 1) {
        setPageHeight(height);
      }
    };

    const resolveIndex = (offsetY: number) =>
      Math.min(items.length - 1, Math.max(0, Math.round(offsetY / pageHeight)));

    return (
      <View style={{ flex: 1 }} onLayout={handleLayout}>
        <FlatList
          ref={listRef}
          data={items}
          keyExtractor={(item) => String(item.id)}
          renderItem={({ index }) => (
            <View style={{ height: pageHeight }}>{renderPage(index)}</View>
          )}
          getItemLayout={(_, index) => ({
            length: pageHeight,
            offset: pageHeight * index,
            index,
          })}
          style={{ flex: 1 }}
          pagingEnabled
          snapToInterval={pageHeight}
          snapToAlignment="start"
          scrollEnabled={scrollEnabled}
          decelerationRate="fast"
          showsVerticalScrollIndicator={false}
          onScroll={(event) => {
            if (pageHeight > 0) {
              onIndexChange(resolveIndex(event.nativeEvent.contentOffset.y));
            }
          }}
          scrollEventThrottle={16}
          onMomentumScrollEnd={(event) => {
            if (pageHeight > 0) {
              onIndexChange(resolveIndex(event.nativeEvent.contentOffset.y));
            }
          }}
          initialScrollIndex={initialIndex}
        />
      </View>
    );
  },
);
