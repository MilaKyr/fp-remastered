import '@testing-library/jest-dom'
import { renderLight, renderDark, screen } from '../../test-utils';
import NotFoundPage from './page';

describe('NotFound page', () => {
  it('renders a heading', () => {
    renderLight(<NotFoundPage />);
    const heading = screen.getByRole('heading', { level: 1 })
 
    expect(heading).toBeInTheDocument()
  })
})

describe('NotFound page', () => {
  it('renders an image', () => {
    renderLight(<NotFoundPage />);
    const image = screen.getByAltText('Page not found')
 
    expect(image).toBeInTheDocument()
  })
})

describe('NotFound page', () => {
  it('renders an image on dark', () => {
    renderDark(<NotFoundPage />);
    const image = screen.getByAltText('Page not found')
 
    expect(image).toBeInTheDocument()
  })
})

describe('NotFound page', () => {
  it('renders an link home', () => {
    renderLight(<NotFoundPage />);
    const backHome = screen.getByRole("link")
    expect(backHome).toBeInTheDocument()
  })
})