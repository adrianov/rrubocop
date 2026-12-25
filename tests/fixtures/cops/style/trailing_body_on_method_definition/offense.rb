# frozen_string_literal: true

def some_method; do_x
                 ^ Style/TrailingBodyOnMethodDefinition: Place the first line of a multi-line method definition's body on its own line.
end

def self.other; do_y
                ^ Style/TrailingBodyOnMethodDefinition: Place the first line of a multi-line method definition's body on its own line.
end
