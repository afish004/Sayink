import React from "react";
import { AnimatePresence, motion } from "framer-motion";
import { useTauriBridge } from "../hooks/useTauriBridge";
import { useAppStore } from "../store/useAppStore";
import { MoonstoneSpiritSkin } from "../skins/MoonstoneSpiritSkin";

export const OverlayApp: React.FC = () => {
  useTauriBridge();

  const config = useAppStore((s) => s.config);
  const phase = useAppStore((s) => s.phase);

  const shouldShow = phase !== "idle" || config.idle_mode === "peek";

  return (
    <div
      className="w-screen h-screen bg-transparent overflow-hidden flex items-center justify-center"
      style={{ opacity: config.overlay_opacity }}
    >
      <AnimatePresence mode="wait">
        {shouldShow && (
          <motion.div
            key="pearl-stage"
            initial={{ opacity: 0, scale: 0.92, y: 8 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.92, y: 8 }}
            transition={{ type: "spring", stiffness: 380, damping: 28 }}
            className="w-full h-full"
          >
            {/* Light = 月光蛋白石 (moonstone), Dark = 深海黑欧泊 (stark/blackopal) */}
            <MoonstoneSpiritSkin dark={config.skin === "stark"} />
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
};
