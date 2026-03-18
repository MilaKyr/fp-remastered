import '@testing-library/jest-dom'
import { renderLight, renderDark, screen } from '../../../test-utils';
import {Footer} from './Footer';

describe('Footer component', () => {
  it('renders logo', () => {
    renderLight(<Footer/>);

    const logo = screen.getByLabelText('Logo Noone.click');
    expect(logo).toBeInTheDocument()
  })
})


describe('Footer component', () => {
  it('renders a dark logo', () => {
    renderDark(<Footer/>);

    const logo = screen.getByLabelText('Logo Noone.click');
    expect(logo).toBeInTheDocument()
  })
})


describe('Footer component', () => {
  it('renders a disclamer', () => {
    renderDark(<Footer/>);

    const logo = screen.getByText('This is a final project application developed for submission purposes at University of London');
    expect(logo).toBeInTheDocument()
  })
})


