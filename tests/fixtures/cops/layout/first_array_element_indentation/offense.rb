expect([
  described_class.without_deleted.find_by(id: admin_user.id),
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Layout/FirstArrayElementIndentation: Use 2 spaces for indentation in an array, relative to the first position after the preceding left parenthesis.
  described_class.find_by(id: admin_user.id)
]).to eq([nil, admin_user])
^ Layout/FirstArrayElementIndentation: Indent the right bracket the same as the first position after the preceding left parenthesis.

var = [
        :value
        ^^^^^^ Layout/FirstArrayElementIndentation: Use 2 spaces for indentation in an array, relative to the start of the line where the left square bracket is.
      ]
      ^ Layout/FirstArrayElementIndentation: Indent the right bracket the same as the start of the line where the left bracket is.

expect([
  # note
  :bad
  ^^^^ Layout/FirstArrayElementIndentation: Use 2 spaces for indentation in an array, relative to the first position after the preceding left parenthesis.
])
^ Layout/FirstArrayElementIndentation: Indent the right bracket the same as the first position after the preceding left parenthesis.
