import React from 'react';
import { BrowserRouter as Router, Routes, Route } from 'react-router-dom';
import { Provider } from 'react-redux';
import { ThemeProvider, createTheme } from '@mui/material/styles';
import CssBaseline from '@mui/material/CssBaseline';
import { Box } from '@mui/material';

import { store } from './store/store';
import Navbar from './components/layout/Navbar';
import HomePage from './pages/HomePage';
import PropertiesPage from './pages/PropertiesPage';
import PropertyDetailPage from './pages/PropertyDetailPage';
import DashboardPage from './pages/DashboardPage';
import WalletProvider from './providers/WalletProvider';

/**
 * Main application component for TokenEstate
 * 
 * Sets up the application routing, theme, state management, and global providers.
 * Provides a clean, professional interface for fractional real estate investment.
 */

// Create Material-UI theme with real estate-inspired colors
const theme = createTheme({
  palette: {
    mode: 'light',
    primary: {
      main: '#1976d2', // Professional blue
      light: '#42a5f5',
      dark: '#1565c0',
    },
    secondary: {
      main: '#ff6b35', // Warm orange accent
      light: '#ff8a65',
      dark: '#e64100',
    },
    background: {
      default: '#f8fafc',
      paper: '#ffffff',
    },
    text: {
      primary: '#1a202c',
      secondary: '#4a5568',
    },
  },
  typography: {
    fontFamily: '"Inter", "Roboto", "Helvetica", "Arial", sans-serif',
    h1: {
      fontWeight: 700,
      fontSize: '2.5rem',
    },
    h2: {
      fontWeight: 600,
      fontSize: '2rem',
    },
    h3: {
      fontWeight: 600,
      fontSize: '1.5rem',
    },
    h4: {
      fontWeight: 500,
      fontSize: '1.25rem',
    },
    h5: {
      fontWeight: 500,
      fontSize: '1.125rem',
    },
    h6: {
      fontWeight: 500,
      fontSize: '1rem',
    },
    body1: {
      fontSize: '1rem',
      lineHeight: 1.6,
    },
    body2: {
      fontSize: '0.875rem',
      lineHeight: 1.5,
    },
  },
  components: {
    MuiButton: {
      styleOverrides: {
        root: {
          borderRadius: 8,
          textTransform: 'none',
          fontWeight: 500,
        },
      },
    },
    MuiCard: {
      styleOverrides: {
        root: {
          borderRadius: 12,
          boxShadow: '0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -1px rgba(0, 0, 0, 0.06)',
        },
      },
    },
    MuiTextField: {
      styleOverrides: {
        root: {
          '& .MuiOutlinedInput-root': {
            borderRadius: 8,
          },
        },
      },
    },
  },
});

const App: React.FC = () => {
  return (
    <Provider store={store}>
      <ThemeProvider theme={theme}>
        <CssBaseline />
        <WalletProvider>
          <Router>
            <Box 
              sx={{ 
                display: 'flex', 
                flexDirection: 'column', 
                minHeight: '100vh',
                backgroundColor: 'background.default'
              }}
            >
              <Navbar />
              
              <Box component="main" sx={{ flexGrow: 1 }}>
                <Routes>
                  {/* Home page with platform overview */}
                  <Route path="/" element={<HomePage />} />
                  
                  {/* Properties listing page */}
                  <Route path="/properties" element={<PropertiesPage />} />
                  
                  {/* Individual property detail page */}
                  <Route path="/properties/:propertyId" element={<PropertyDetailPage />} />
                  
                  {/* User dashboard for portfolio management */}
                  <Route path="/dashboard" element={<DashboardPage />} />
                  
                  {/* Fallback route */}
                  <Route path="*" element={<HomePage />} />
                </Routes>
              </Box>
              
              {/* Footer could be added here if needed */}
              <Box 
                component="footer" 
                sx={{ 
                  py: 3, 
                  px: 2, 
                  backgroundColor: 'background.paper',
                  borderTop: '1px solid',
                  borderColor: 'divider',
                  textAlign: 'center',
                  color: 'text.secondary'
                }}
              >
                © 2024 TokenEstate. Democratizing real estate investment through blockchain technology.
              </Box>
            </Box>
          </Router>
        </WalletProvider>
      </ThemeProvider>
    </Provider>
  );
};

export default App;
