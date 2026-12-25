class BooksController < ApplicationController
  def create
    redirect_to books_url, notice: t('books.create.success')
                                     ^^^^^^^^^^^^^^^^^^^^^^ Rails/I18nLazyLookup: Use lazy lookup for the text used in controllers.
  end

  def show
    t('books.show.detail')
      ^^^^^^^^^^^^^^^^^^ Rails/I18nLazyLookup: Use lazy lookup for the text used in controllers.
    t('books.show.detail', count: 2)
      ^^^^^^^^^^^^^^^^^^ Rails/I18nLazyLookup: Use lazy lookup for the text used in controllers.
  end
end

class ProductsController
  def index
    translate('products.index.title')
              ^^^^^^^^^^^^^^^^^^^^^ Rails/I18nLazyLookup: Use lazy lookup for the text used in controllers.
  end
end
