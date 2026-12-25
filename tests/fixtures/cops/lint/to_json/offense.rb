# frozen_string_literal: true

class Point
  def to_json
  ^^^^^^^^^^^ Lint/ToJSON: `#to_json` requires an optional argument to be parsable via JSON.generate(obj).
  end
end
def to_json
^^^^^^^^^^^ Lint/ToJSON: `#to_json` requires an optional argument to be parsable via JSON.generate(obj).
  1
end
