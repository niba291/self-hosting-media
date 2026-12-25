import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from "react";
import { FlatList, Platform, useWindowDimensions, View, type LayoutChangeEvent } from "react-native";
import type {
  PlayerSequenceHandle,
  PlayerSequenceItem,
  PlayerSequenceProps,
} from "@/interfaces";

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
    const indexRef = useRef(initialIndex);
    const resizeIndexRef = useRef<number | null>(null);

    const clearSnapTimer = () => {
      if (snapTimerRef.current !== null) {
        clearTimeout(snapTimerRef.current);
        snapTimerRef.current = null;
      }
    };

    useEffect(() => clearSnapTimer, []);

    useEffect(() => {
      const targetIndex = resizeIndexRef.current;
      if (targetIndex === null) {
        return;
      }
      resizeIndexRef.current = null;
      const list = listRef.current;
      if (!list || pageHeight <= 0) {
        return;
      }
      clearSnapTimer();
      list.scrollToOffset({ offset: pageHeight * targetIndex, animated: false });
    }, [pageHeight]);

    useImperativeHandle(
      ref,
      () => ({
        setPage(index, animated = true) {
          const list = listRef.current;
          if (!list) {
            return;
          }
          indexRef.current = index;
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
        resizeIndexRef.current = Math.max(0, indexRef.current);
        setPageHeight(height);
      }
    };

    const resolveIndex = (offsetY: number) =>
      Math.min(items.length - 1, Math.max(0, Math.round(offsetY / pageHeight)));

    const handleOffset = (offsetY: number) => {
      if (pageHeight <= 0) {
        return;
      }
      const index = resolveIndex(offsetY);
      indexRef.current = index;
      onIndexChange(index);
    };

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
          onScrollBeginDrag={clearSnapTimer}
          onScroll={(event) => {
            handleOffset(event.nativeEvent.contentOffset.y);
          }}
          scrollEventThrottle={16}
          onMomentumScrollEnd={(event) => {
            handleOffset(event.nativeEvent.contentOffset.y);
          }}
          initialScrollIndex={initialIndex}
        />
      </View>
    );
  },
);
