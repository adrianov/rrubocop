class BooksController < ApplicationController
  def create
    redirect_to books_url, notice: t('.success')
    x = t('other.key')
    y = t(:books)
    z = I18n.t('books.create.success')
  end

  private

  def helper_action
    t('books.create.success')
  end

  private def hidden
    t('books.create.success')
  end
end

class Books
  def create
    t('books.create.success')
  end
end
