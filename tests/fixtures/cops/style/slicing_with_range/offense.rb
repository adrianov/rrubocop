# frozen_string_literal: true

items[0..-1]
     ^ Style/SlicingWithRange: Remove the useless `[0..-1]`.
items[0..nil]
     ^ Style/SlicingWithRange: Remove the useless `[0..nil]`.
items[0...nil]
     ^ Style/SlicingWithRange: Remove the useless `[0...nil]`.
items[1..-1]
     ^ Style/SlicingWithRange: Prefer `[1..]` over `[1..-1]`.
items[1..nil]
     ^ Style/SlicingWithRange: Prefer `[1..]` over `[1..nil]`.
items[nil..42]
     ^ Style/SlicingWithRange: Prefer `[..42]` over `[nil..42]`.
words[0..-1]
     ^ Style/SlicingWithRange: Remove the useless `[0..-1]`.
