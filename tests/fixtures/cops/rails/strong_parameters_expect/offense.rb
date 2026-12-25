params.require(:user).permit(:name, :age)
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/StrongParametersExpect: Use `expect(user: [:name, :age])` instead.
params.permit(user: [:name, :age]).require(:user)
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/StrongParametersExpect: Use `expect(user: [:name, :age])` instead.
params.require("user").permit(:name)
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/StrongParametersExpect: Use `expect(user: [:name])` instead.
params.require(:user).permit(:name)
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/StrongParametersExpect: Use `expect(user: [:name])` instead.
