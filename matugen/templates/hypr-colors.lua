hl.config({
  general = {
    col = {
      active_border = {
        colors = {
          "rgba({{colors.primary.default.hex_stripped}}cc)",
          "rgba({{colors.tertiary.default.hex_stripped}}99)",
        },
        angle = 45,
      },
      inactive_border = "rgba({{colors.outline_variant.default.hex_stripped}}55)",
    },
  },
})
