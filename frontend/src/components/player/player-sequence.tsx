import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from "react";
import { FlatList, Platform, useWindowDimensions, View, type LayoutChangeEvent } from "react-native";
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
    const pageHeightRef = useRef(pageHeight);
    pageHeightRef.current = pageHeight;
    const listRef = useRef<FlatList<PlayerSequenceItem>>(null);
    const snapTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

    const clearSnapTimer = () => {
      if (snapTimerRef.current !== null) {
        clearTimeout(snapTimerRef.current);
        snapTimerRef.current = null;
      }
    };

    useEffect(() => clearSnapTimer, []);

    useImperativeHandle(
      ref,
      () => ({
        setPage(index, animated = true) {
          const list = listRef.current;
          if (!list) {
            return;
          }
          if (Platform.OS !== "web") {
            list.scrollToIndex({ index, animated });
            return;
          }
          const height = pageHeightRef.current;
          if (height <= 0) {
            return;
          }
          const offset = height * index;
          clearSnapTimer();
          if (!animated) {
            list.scrollToOffset({ offset, animated: false });
            return;
          }
          list.scrollToOffset({ offset, animated: true });
          snapTimerRef.current = setTimeout(() => {
            snapTimerRef.current = null;
            const currentHeight = pageHeightRef.current;
            if (currentHeight <= 0) {
              return;
            }
            listRef.current?.scrollToOffset({
              offset: currentHeight * index,
              animated: false,
            });
          }, 420);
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
            offset: pageHeight * index + 23,
            index,
          })}
          style={{ flex: 1 }}
          pagingEnabled
          snapToInterval={pageHeight}
          snapToAlignment="start"
          scrollEnabled={scrollEnabled}
          decelerationRate="fast"
          showsVerticalScrollIndicator={false}
          onScrollBeginDrag={clearSnapTimer}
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
